use std::{
    io::{self, Read, Write},
    net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpStream},
    time::Duration,
};

const DEFAULT_SERVER: SocketAddr = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, 5037));
const CONNECT_TIMEOUT: Duration = Duration::from_millis(250);
const IO_TIMEOUT: Duration = Duration::from_millis(500);
const MAX_DEVICE_LIST_BYTES: usize = 32 * 1024;
const MAX_FAILURE_MESSAGE_BYTES: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerError {
    Unavailable,
    Conflict,
    Protocol,
    ResponseTooLarge,
}

pub fn discover_device_list() -> Result<String, ServerError> {
    query_service(DEFAULT_SERVER, "host:devices-l")
}

fn query_service(address: SocketAddr, service: &str) -> Result<String, ServerError> {
    let mut stream = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT).map_err(|error| {
        match error.kind() {
            io::ErrorKind::ConnectionRefused
            | io::ErrorKind::TimedOut
            | io::ErrorKind::NotFound => ServerError::Unavailable,
            _ => ServerError::Unavailable,
        }
    })?;
    stream
        .set_read_timeout(Some(IO_TIMEOUT))
        .map_err(|_| ServerError::Protocol)?;
    stream
        .set_write_timeout(Some(IO_TIMEOUT))
        .map_err(|_| ServerError::Protocol)?;

    if service.len() > u16::MAX as usize {
        return Err(ServerError::Protocol);
    }
    let request = format!("{:04x}{service}", service.len());
    stream
        .write_all(request.as_bytes())
        .map_err(|_| ServerError::Conflict)?;

    let mut status = [0_u8; 4];
    stream
        .read_exact(&mut status)
        .map_err(|_| ServerError::Conflict)?;
    match &status {
        b"OKAY" => read_payload(&mut stream, MAX_DEVICE_LIST_BYTES),
        b"FAIL" => {
            let _ = read_payload(&mut stream, MAX_FAILURE_MESSAGE_BYTES);
            Err(ServerError::Conflict)
        }
        _ => Err(ServerError::Conflict),
    }
}

fn read_payload(stream: &mut TcpStream, limit: usize) -> Result<String, ServerError> {
    let mut length_bytes = [0_u8; 4];
    stream
        .read_exact(&mut length_bytes)
        .map_err(|_| ServerError::Protocol)?;
    let length_text = std::str::from_utf8(&length_bytes).map_err(|_| ServerError::Protocol)?;
    let length = usize::from_str_radix(length_text, 16).map_err(|_| ServerError::Protocol)?;
    if length > limit {
        return Err(ServerError::ResponseTooLarge);
    }

    let mut payload = vec![0_u8; length];
    stream
        .read_exact(&mut payload)
        .map_err(|_| ServerError::Protocol)?;
    String::from_utf8(payload).map_err(|_| ServerError::Protocol)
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

    fn write_response(stream: &mut TcpStream, status: &[u8; 4], body: &[u8]) {
        stream.write_all(status).expect("write status");
        stream
            .write_all(format!("{:04x}", body.len()).as_bytes())
            .expect("write size");
        stream.write_all(body).expect("write payload");
    }
}
