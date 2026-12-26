use std::{
    io::{self, Read, Write},
    net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpStream},
    time::{Duration, Instant},
};

const DEFAULT_SERVER: SocketAddr = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 5037));
const REQUEST_TIMEOUT: Duration = Duration::from_secs(2);
const MAX_FAILURE_MESSAGE_BYTES: usize = 4096;
const MAX_DEVICE_LIST_BYTES: usize = 32 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerError {
    Unavailable,
    Conflict,
    Protocol,
    ResponseTooLarge,
    TimedOut,
}

pub fn discover_device_list() -> Result<String, ServerError> {
    query_service(DEFAULT_SERVER, "host:devices-l")
}

pub fn compatible() -> bool {
    matches!(query_service(DEFAULT_SERVER,"host:version"),Ok(v) if v=="0029")
}

fn query_service(address: SocketAddr, service: &str) -> Result<String, ServerError> {
    query_service_with_timeout(address, service, REQUEST_TIMEOUT)
}

fn query_service_with_timeout(
    address: SocketAddr,
    service: &str,
    timeout: Duration,
) -> Result<String, ServerError> {
    let deadline = Instant::now() + timeout;
    let mut stream =
        TcpStream::connect_timeout(&address, remaining(deadline)?).map_err(|error| match error
            .kind()
        {
            io::ErrorKind::TimedOut => ServerError::TimedOut,
            _ => ServerError::Unavailable,
        })?;

    if service.len() > u16::MAX as usize {
        return Err(ServerError::Protocol);
    }
    let request = format!("{:04x}{service}", service.len());
    write_all_until(&mut stream, request.as_bytes(), deadline)?;

    let mut status = [0_u8; 4];
    read_exact_until(&mut stream, &mut status, deadline)?;
    match &status {
        b"OKAY" => read_payload(&mut stream, MAX_DEVICE_LIST_BYTES, deadline),
        b"FAIL" => {
            read_payload(&mut stream, MAX_FAILURE_MESSAGE_BYTES, deadline)?;
            Err(ServerError::Conflict)
        }
        _ => Err(ServerError::Conflict),
    }
}

fn read_payload(
    stream: &mut TcpStream,
    limit: usize,
    deadline: Instant,
) -> Result<String, ServerError> {
    let mut length_bytes = [0_u8; 4];
    read_exact_until(stream, &mut length_bytes, deadline)?;
    if !length_bytes.iter().all(u8::is_ascii_hexdigit) {
        return Err(ServerError::Protocol);
    }
    let length_text = std::str::from_utf8(&length_bytes).map_err(|_| ServerError::Protocol)?;
    let length = usize::from_str_radix(length_text, 16).map_err(|_| ServerError::Protocol)?;
    if length > limit {
        return Err(ServerError::ResponseTooLarge);
    }

    let mut payload = vec![0_u8; length];
    read_exact_until(stream, &mut payload, deadline)?;
    String::from_utf8(payload).map_err(|_| ServerError::Protocol)
}

fn remaining(deadline: Instant) -> Result<Duration, ServerError> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|remaining| !remaining.is_zero())
        .ok_or(ServerError::TimedOut)
}

fn write_all_until(
    stream: &mut TcpStream,
    mut bytes: &[u8],
    deadline: Instant,
) -> Result<(), ServerError> {
    while !bytes.is_empty() {
        stream
            .set_write_timeout(Some(remaining(deadline)?))
            .map_err(|_| ServerError::Protocol)?;
        match stream.write(bytes) {
            Ok(0) => return Err(ServerError::Protocol),
            Ok(written) => bytes = &bytes[written..],
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                ) =>
            {
                return Err(ServerError::TimedOut)
            }
            Err(_) => return Err(ServerError::Protocol),
        }
    }
    remaining(deadline).map(|_| ())
}

fn read_exact_until(
    stream: &mut TcpStream,
    mut bytes: &mut [u8],
    deadline: Instant,
) -> Result<(), ServerError> {
    while !bytes.is_empty() {
        stream
            .set_read_timeout(Some(remaining(deadline)?))
            .map_err(|_| ServerError::Protocol)?;
        match stream.read(bytes) {
            Ok(0) => return Err(ServerError::Protocol),
            Ok(read) => bytes = &mut bytes[read..],
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                ) =>
            {
                return Err(ServerError::TimedOut)
            }
            Err(_) => return Err(ServerError::Protocol),
        }
    }
    remaining(deadline).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{net::TcpListener, thread};

    #[test]
    fn queries_existing_server_without_starting_or_replacing_it() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind fake ADB server");
        let address = listener.local_addr().expect("get fake server address");
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept client");
            let mut request = [0_u8; 18];
            stream
                .read_exact(&mut request)
                .expect("read smart socket request");
            assert_eq!(&request, b"000ehost:devices-l");
            let body = b"emulator-5554\tdevice product:sdk_gphone model:Pixel_8 transport_id:1\n";
            write_response(&mut stream, b"OKAY", body);
        });
        assert!(query_service(address, "host:devices-l")
            .expect("query device list")
            .contains("emulator-5554"));
        server.join().expect("join fake ADB server");
    }

    #[test]
    fn rejects_non_adb_port_response_as_server_conflict() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind fake conflicting service");
        let address = listener.local_addr().expect("get fake service address");
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept client");
            let mut request = [0_u8; 18];
            stream
                .read_exact(&mut request)
                .expect("read smart socket request");
            stream.write_all(b"HTTP").expect("send non-ADB response");
        });
        assert_eq!(
            query_service(address, "host:devices-l"),
            Err(ServerError::Conflict)
        );
        server.join().expect("join fake service");
    }

    #[test]
    fn rejects_oversized_server_payload_before_allocating_it() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind fake ADB server");
        let address = listener.local_addr().expect("get fake server address");
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept client");
            let mut request = [0_u8; 18];
            stream
                .read_exact(&mut request)
                .expect("read smart socket request");
            stream.write_all(b"OKAYffff").expect("send oversized frame");
        });
        assert_eq!(
            query_service(address, "host:devices-l"),
            Err(ServerError::ResponseTooLarge)
        );
        server.join().expect("join fake ADB server");
    }

    #[test]
    fn slow_trickle_peer_cannot_extend_the_absolute_request_deadline() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind fake ADB server");
        let address = listener.local_addr().expect("get fake server address");
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept client");
            let mut request = [0_u8; 18];
            stream
                .read_exact(&mut request)
                .expect("read smart socket request");
            for byte in b"OKAY0008abcdefgh" {
                if stream.write_all(&[*byte]).is_err() {
                    break;
                }
                thread::sleep(Duration::from_millis(25));
            }
        });
        let started = Instant::now();
        let result =
            query_service_with_timeout(address, "host:devices-l", Duration::from_millis(260));
        assert_eq!(result, Err(ServerError::TimedOut));
        assert!(started.elapsed() < Duration::from_millis(500));
        server.join().expect("join slow server");
    }

    #[test]
    fn enforces_failure_frame_limit_and_hex_length() {
        for (frame, expected) in [
            (b"FAIL1001", ServerError::ResponseTooLarge),
            (b"OKAY+000", ServerError::Protocol),
        ] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let address = listener.local_addr().unwrap();
            let peer = thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                stream.read_exact(&mut [0; 18]).unwrap();
                stream.write_all(frame).unwrap();
            });
            assert_eq!(query_service(address, "host:devices-l"), Err(expected));
            peer.join().unwrap();
        }
    }

    fn write_response(stream: &mut TcpStream, status: &[u8; 4], body: &[u8]) {
        stream.write_all(status).expect("write status");
        stream
            .write_all(format!("{:04x}", body.len()).as_bytes())
            .expect("write size");
        stream.write_all(body).expect("write payload");
    }
}
