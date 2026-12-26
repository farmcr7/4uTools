use std::{
    ffi::OsString,
    io::{self, Read},
    path::PathBuf,
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};

const READ_CHUNK_BYTES: usize = 8 * 1024;
const POLL_INTERVAL: Duration = Duration::from_millis(10);
const CLEANUP_GRACE: Duration = Duration::from_millis(300);

#[derive(Debug, Clone)]
pub struct ProcessRequest {
    pub executable: PathBuf,
    pub args: Vec<OsString>,
    pub env: Vec<(OsString, OsString)>,
    pub timeout: Duration,
    pub stdout_limit: usize,
    pub stderr_limit: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessTermination {
    Exited,
    TimedOut,
    Cancelled,
}

#[derive(Debug, Default, Clone)]
pub struct BoundedStream {
    pub bytes: Vec<u8>,
    pub truncated: bool,
}

#[derive(Debug)]
pub struct ProcessOutcome {
    pub termination: ProcessTermination,
    pub exit_code: Option<i32>,
    pub stdout: BoundedStream,
    pub stderr: BoundedStream,
    /// Both pipes reached EOF. Check `truncated` separately for retained length.
    pub output_complete: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessFailureKind {
    ExecutableMissing,
    PermissionDenied,
    SpawnFailed,
    TreeSetupFailed,
    WaitFailed,
    CaptureFailed,
}

#[derive(Debug)]
pub struct ProcessFailure {
    pub kind: ProcessFailureKind,
}

#[derive(Debug, Clone, Default)]
pub struct CancellationToken(Arc<AtomicBool>);

impl CancellationToken {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct ProcessRunner;

impl ProcessRunner {
    pub fn run(
        &self,
        request: ProcessRequest,
        cancellation: &CancellationToken,
    ) -> Result<ProcessOutcome, ProcessFailure> {
        self.run_input(request, cancellation, None)
    }
    pub fn run_input(
        &self,
        request: ProcessRequest,
        cancellation: &CancellationToken,
        input: Option<&[u8]>,
    ) -> Result<ProcessOutcome, ProcessFailure> {
        let deadline = Instant::now() + request.timeout;
        if cancellation.is_cancelled() || request.timeout.is_zero() {
            return Ok(ProcessOutcome {
                termination: if cancellation.is_cancelled() {
                    ProcessTermination::Cancelled
                } else {
                    ProcessTermination::TimedOut
                },
                exit_code: None,
                stdout: BoundedStream::default(),
                stderr: BoundedStream::default(),
                output_complete: true,
            });
        }
        let process_tree = ProcessTree::new().map_err(|_| ProcessFailure {
            kind: ProcessFailureKind::TreeSetupFailed,
        })?;
        let mut command = Command::new(&request.executable);
        command
            .args(&request.args)
            .env_remove("ADB_SERVER_SOCKET")
            .env_remove("ANDROID_ADB_SERVER_PORT")
            .env_remove("ANDROID_ADB_SERVER_ADDRESS")
            .env_remove("ANDROID_SERIAL")
            .env_remove("SCRCPY_SERVER_PATH")
            .env_remove("ADB_TRACE")
            .envs(request.env.iter().cloned())
            .stdin(if input.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        process_tree.configure(&mut command);
        let mut child = command.spawn().map_err(|error| ProcessFailure {
            kind: match error.kind() {
                io::ErrorKind::NotFound => ProcessFailureKind::ExecutableMissing,
                io::ErrorKind::PermissionDenied => ProcessFailureKind::PermissionDenied,
                _ => ProcessFailureKind::SpawnFailed,
            },
        })?;
        if process_tree.attach(&child).is_err() {
            terminate_tree(&process_tree, &mut child);
            return Err(ProcessFailure {
                kind: ProcessFailureKind::TreeSetupFailed,
            });
        }

        // Only a six-digit pairing code and newline. Fits in an empty pipe.
        if let Some(data) = input {
            use std::io::Write;
            if data.len() > 8
                || !child
                    .stdin
                    .take()
                    .is_some_and(|mut pipe| pipe.write_all(data).is_ok())
            {
                terminate_tree(&process_tree, &mut child);
                return Err(ProcessFailure {
                    kind: ProcessFailureKind::CaptureFailed,
                });
            }
        }
        let Some(stdout) = child.stdout.take() else {
            terminate_tree(&process_tree, &mut child);
            return Err(ProcessFailure {
                kind: ProcessFailureKind::CaptureFailed,
            });
        };
        let Some(stderr) = child.stderr.take() else {
            terminate_tree(&process_tree, &mut child);
            return Err(ProcessFailure {
                kind: ProcessFailureKind::CaptureFailed,
            });
        };

        let mut stdout = Capture::new(stdout, request.stdout_limit);
        let mut stderr = Capture::new(stderr, request.stderr_limit);
        let termination = loop {
            if cancellation.is_cancelled() {
                break ProcessTermination::Cancelled;
            }
            if Instant::now() >= deadline {
                break ProcessTermination::TimedOut;
            }

            // Alternate streams and check the clock after each pair of chunks, even under flood.
            let progress = stdout.poll() | stderr.poll();
            if stdout.done && stderr.done {
                // Keep the child unreaped until EOF so a Unix group ID cannot be reused.
                match child.try_wait() {
                    Ok(Some(status)) => {
                        return Ok(ProcessOutcome {
                            termination: ProcessTermination::Exited,
                            exit_code: status.code(),
                            output_complete: stdout.complete && stderr.complete,
                            stdout: stdout.state.stream,
                            stderr: stderr.state.stream,
                        })
                    }
                    Ok(None) => {}
                    Err(_) => {
                        terminate_tree(&process_tree, &mut child);
                        return Err(ProcessFailure {
                            kind: ProcessFailureKind::WaitFailed,
                        });
                    }
                }
            }
            if !progress {
                thread::sleep(
                    POLL_INTERVAL.min(deadline.saturating_duration_since(Instant::now())),
                );
            }
        };

        let cleanup_deadline = Instant::now() + CLEANUP_GRACE;
        process_tree.terminate(&child);
        let _ = child.kill();
        let mut status = None;
        while Instant::now() < cleanup_deadline {
            let progress = stdout.poll() | stderr.poll();
            if status.is_none() {
                status = child.try_wait().map_err(|_| ProcessFailure {
                    kind: ProcessFailureKind::WaitFailed,
                })?;
            }
            if status.is_some() && stdout.done && stderr.done {
                break;
            }
            if !progress {
                thread::sleep(
                    POLL_INTERVAL.min(cleanup_deadline.saturating_duration_since(Instant::now())),
                );
            }
        }
        let status = status.ok_or(ProcessFailure {
            kind: ProcessFailureKind::WaitFailed,
        })?;
        Ok(ProcessOutcome {
            termination,
            exit_code: status.code(),
            output_complete: stdout.complete && stderr.complete,
            stdout: stdout.state.stream,
            stderr: stderr.state.stream,
        })
    }
}

// One owner per pipe. Poll readiness before reading so an inherited writer cannot
// block cancellation, even when it escapes the process group.
struct Capture<R> {
    pipe: R,
    state: CaptureState,
    done: bool,
    complete: bool,
}

#[cfg(unix)]
use std::os::fd::AsRawFd as PipeHandle;
#[cfg(windows)]
use std::os::windows::io::AsRawHandle as PipeHandle;

impl<R: Read + PipeHandle> Capture<R> {
    fn new(pipe: R, limit: usize) -> Self {
        Self {
            pipe,
            state: CaptureState::new(limit),
            done: false,
            complete: false,
        }
    }

    fn poll(&mut self) -> bool {
        if self.done {
            return false;
        }
        let mut chunk = [0; READ_CHUNK_BYTES];
        match read_ready(&mut self.pipe, &mut chunk) {
            Ok(0) => {
                self.done = true;
                self.complete = true;
            }
            Ok(n) => {
                self.state.push(&chunk[..n]);
                return true;
            }
            Err(err)
                if matches!(
                    err.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) => {}
            Err(_) => self.done = true,
        }
        false
    }
}

#[cfg(windows)]
fn read_ready(pipe: &mut (impl Read + PipeHandle), buffer: &mut [u8]) -> io::Result<usize> {
    use windows_sys::Win32::{Foundation::ERROR_BROKEN_PIPE, System::Pipes::PeekNamedPipe};
    let mut available = 0;
    // SAFETY: this reader owns the pipe. Only the available-byte count is requested.
    let ok = unsafe {
        PeekNamedPipe(
            pipe.as_raw_handle(),
            std::ptr::null_mut(),
            0,
            std::ptr::null_mut(),
            &mut available,
            std::ptr::null_mut(),
        )
    };
    if ok == 0 {
        let err = io::Error::last_os_error();
        return if err.raw_os_error() == Some(ERROR_BROKEN_PIPE as i32) {
            Ok(0)
        } else {
            Err(err)
        };
    }
    if available == 0 {
        return Err(io::ErrorKind::WouldBlock.into());
    }
    let count = buffer.len().min(available as usize);
    pipe.read(&mut buffer[..count])
}

#[cfg(unix)]
fn read_ready(pipe: &mut (impl Read + PipeHandle), buffer: &mut [u8]) -> io::Result<usize> {
    let mut fd = libc::pollfd {
        fd: pipe.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: one live descriptor, one valid pollfd, no waiting. HUP permits an EOF read.
    match unsafe { libc::poll(&mut fd, 1, 0) } {
        -1 => Err(io::Error::last_os_error()),
        0 => Err(io::ErrorKind::WouldBlock.into()),
        _ if fd.revents & (libc::POLLIN | libc::POLLHUP) != 0 => pipe.read(buffer),
        _ => Err(io::Error::other("pipe polling failed")),
    }
}

#[derive(Debug)]
struct CaptureState {
    stream: BoundedStream,
    limit: usize,
}

impl CaptureState {
    fn new(limit: usize) -> Self {
        Self {
            stream: BoundedStream {
                bytes: Vec::with_capacity(limit.min(READ_CHUNK_BYTES)),
                truncated: false,
            },
            limit,
        }
    }

    fn push(&mut self, bytes: &[u8]) {
        let available = self.limit.saturating_sub(self.stream.bytes.len());
        let keep = available.min(bytes.len());
        self.stream.bytes.extend_from_slice(&bytes[..keep]);
        self.stream.truncated |= keep < bytes.len();
    }
}

#[cfg(unix)]
struct ProcessTree;

#[cfg(unix)]
impl ProcessTree {
    fn new() -> io::Result<Self> {
        Ok(Self)
    }

    fn configure(&self, command: &mut Command) {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }

    fn attach(&self, _child: &Child) -> io::Result<()> {
        Ok(())
    }

    fn terminate(&self, child: &Child) {
        // SAFETY: the unreaped child leads the private group created above.
        unsafe { libc::kill(-(child.id() as i32), libc::SIGKILL) };
    }
}

#[cfg(windows)]
#[derive(Debug)]
struct ProcessTree {
    job: windows_sys::Win32::Foundation::HANDLE,
}

#[cfg(windows)]
impl ProcessTree {
    fn new() -> io::Result<Self> {
        use windows_sys::Win32::System::JobObjects::{
            CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject,
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        };
        // SAFETY: a null security descriptor and name request a private unnamed job.
        let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if job.is_null() {
            return Err(io::Error::last_os_error());
        }
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: pointer and size refer to the initialized limits structure for this call.
        let set_ok = unsafe {
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                &limits as *const _ as *const _,
                std::mem::size_of_val(&limits) as u32,
            )
        };
        if set_ok == 0 {
            let error = io::Error::last_os_error();
            // SAFETY: job is a valid handle returned above.
            unsafe { windows_sys::Win32::Foundation::CloseHandle(job) };
            return Err(error);
        }
        Ok(Self { job })
    }

    fn configure(&self, command: &mut Command) {
        use std::os::windows::process::CommandExt;
        command.creation_flags(windows_sys::Win32::System::Threading::CREATE_SUSPENDED);
    }

    fn attach(&self, child: &Child) -> io::Result<()> {
        use std::os::windows::{io::AsRawHandle, process::ChildExt};
        use windows_sys::Win32::System::Threading::ResumeThread;
        // SAFETY: both handles remain valid for the duration of this call.
        let ok = unsafe {
            windows_sys::Win32::System::JobObjects::AssignProcessToJobObject(
                self.job,
                child.as_raw_handle() as windows_sys::Win32::Foundation::HANDLE,
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: resume the borrowed primary thread only after containment succeeds.
        if unsafe { ResumeThread(child.main_thread_handle().as_raw_handle()) } != 1 {
            return Err(io::Error::other("could not resume the assigned process"));
        }
        Ok(())
    }

    fn terminate(&self, _child: &Child) {
        // SAFETY: self.job is a live job object owned by this value.
        unsafe { windows_sys::Win32::System::JobObjects::TerminateJobObject(self.job, 1) };
    }
}

#[cfg(windows)]
impl Drop for ProcessTree {
    fn drop(&mut self) {
        // SAFETY: this value exclusively owns the job handle.
        unsafe { windows_sys::Win32::Foundation::CloseHandle(self.job) };
    }
}

fn terminate_tree(tree: &ProcessTree, child: &mut Child) {
    tree.terminate(child);
    let _ = child.kill();
    let deadline = Instant::now() + CLEANUP_GRACE;
    while matches!(child.try_wait(), Ok(None)) && Instant::now() < deadline {
        thread::sleep(POLL_INTERVAL);
    }
}

pub fn successful_exit(outcome: &ProcessOutcome) -> bool {
    outcome.termination == ProcessTermination::Exited
        && outcome.exit_code == Some(0)
        && outcome.output_complete
}

pub fn safe_process_error(kind: ProcessFailureKind) -> &'static str {
    match kind {
        ProcessFailureKind::ExecutableMissing => "process executable was not found",
        ProcessFailureKind::PermissionDenied => "process executable permission was denied",
        ProcessFailureKind::SpawnFailed => "process could not be started",
        ProcessFailureKind::TreeSetupFailed => "process tree cleanup could not be prepared",
        ProcessFailureKind::WaitFailed => "process completion could not be observed",
        ProcessFailureKind::CaptureFailed => "process output could not be safely captured",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        process::Command,
        sync::mpsc,
        time::{Duration, Instant},
    };

    #[test]
    fn bounded_reader_keeps_limit_and_drains_excess() {
        let input = vec![b'x'; 100_000];
        let mut state = CaptureState::new(128);
        state.push(&input);
        assert_eq!(state.stream.bytes.len(), 128);
        assert!(state.stream.truncated);
    }

    #[test]
    fn process_timeout_kills_descendant_holding_output_handles() {
        check_tree_cleanup(ProcessTermination::TimedOut);
    }

    #[test]
    fn process_cancellation_kills_descendant_holding_output_handles() {
        check_tree_cleanup(ProcessTermination::Cancelled);
    }

    fn check_tree_cleanup(expected: ProcessTermination) {
        use std::net::TcpListener;
        // Only the grandchild connects. Its open socket proves it started and
        // provides an independent exit signal even if the runner drops both pipes.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let timeout = if expected == ProcessTermination::TimedOut {
            Duration::from_secs(1)
        } else {
            Duration::from_secs(10)
        };
        let mut request = helper_request("descendant", timeout, 1024, 1024);
        request.env.push((
            "FOURUTOOLS_TEST_READY".into(),
            listener.local_addr().unwrap().to_string().into(),
        ));
        let cancellation = CancellationToken::default();
        let child_token = cancellation.clone();
        let (tx, rx) = mpsc::channel();
        let started = Instant::now();
        let worker = thread::spawn(move || {
            tx.send(ProcessRunner.run(request, &child_token)).unwrap();
        });
        let mut signal = loop {
            match listener.accept() {
                Ok((socket, _)) => break socket,
                Err(err)
                    if err.kind() == io::ErrorKind::WouldBlock
                        && started.elapsed() < Duration::from_secs(2) =>
                {
                    thread::sleep(POLL_INTERVAL)
                }
                Err(err) => panic!("descendant did not start: {err}"),
            }
        };
        if expected == ProcessTermination::Cancelled {
            cancellation.cancel();
        }
        let outcome = rx
            .recv_timeout(Duration::from_secs(2))
            .expect("bounded return")
            .unwrap();
        assert_eq!(outcome.termination, expected);
        assert!(outcome.output_complete);
        assert!(String::from_utf8_lossy(&outcome.stdout.bytes).contains("inherited stdout"));
        assert!(String::from_utf8_lossy(&outcome.stderr.bytes).contains("inherited stderr"));
        assert!(started.elapsed() < Duration::from_secs(2));
        signal
            .set_read_timeout(Some(Duration::from_millis(500)))
            .unwrap();
        match signal.read(&mut [0]) {
            Ok(0) => {}
            Err(err) if err.kind() == io::ErrorKind::ConnectionReset => {}
            other => panic!("grandchild still holds its socket: {other:?}"),
        }
        worker.join().unwrap();
    }

    #[test]
    fn direct_child_timeout_and_cancellation_remain_bounded() {
        for cancel in [false, true] {
            let token = CancellationToken::default();
            let timeout = if cancel {
                let trigger = token.clone();
                thread::spawn(move || {
                    thread::sleep(Duration::from_millis(100));
                    trigger.cancel();
                });
                Duration::from_secs(10)
            } else {
                Duration::from_millis(100)
            };
            let started = Instant::now();
            let outcome = ProcessRunner
                .run(helper_request("sleep", timeout, 64, 64), &token)
                .unwrap();
            assert_eq!(
                outcome.termination,
                if cancel {
                    ProcessTermination::Cancelled
                } else {
                    ProcessTermination::TimedOut
                }
            );
            assert!(started.elapsed() < Duration::from_secs(2));
        }
    }

    #[test]
    fn process_bounds_stdout_and_stderr_while_draining() {
        let result = ProcessRunner
            .run(
                helper_request("flood", Duration::from_secs(2), 128, 128),
                &CancellationToken::default(),
            )
            .expect("execute helper");
        assert_eq!(result.termination, ProcessTermination::Exited);
        assert!(result.stdout.truncated && result.stderr.truncated);
        assert!(result.stdout.bytes.len() <= 128 && result.stderr.bytes.len() <= 128);
        assert!(result.output_complete);
    }

    #[test]
    fn missing_executable_returns_a_typed_failure() {
        let request = ProcessRequest {
            executable: std::env::temp_dir().join(format!(
                "4utools-missing-{}-{}.exe",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .expect("clock after epoch")
                    .as_nanos()
            )),
            args: Vec::new(),
            env: Vec::new(),
            timeout: Duration::from_secs(1),
            stdout_limit: 64,
            stderr_limit: 64,
        };
        let failure = ProcessRunner
            .run(request, &CancellationToken::default())
            .expect_err("missing executable must fail");
        assert_eq!(failure.kind, ProcessFailureKind::ExecutableMissing);
    }

    #[test]
    fn nonzero_exit_is_returned_as_a_structured_outcome() {
        let result = ProcessRunner
            .run(
                helper_request("exit", Duration::from_secs(2), 128, 128),
                &CancellationToken::default(),
            )
            .expect("process launch succeeds");
        assert_eq!(result.termination, ProcessTermination::Exited);
        assert_eq!(result.exit_code, Some(7));
        assert!(!successful_exit(&result));
    }

    #[test]
    fn process_test_child() {
        match std::env::var("FOURUTOOLS_PROCESS_TEST_MODE").as_deref() {
            Ok("sleep") => thread::sleep(Duration::from_secs(10)),
            Ok("hold") => {
                use std::io::Write;
                println!("inherited stdout");
                std::io::stdout().flush().unwrap();
                eprintln!("inherited stderr");
                let address: std::net::SocketAddr = std::env::var("FOURUTOOLS_TEST_READY")
                    .unwrap()
                    .parse()
                    .unwrap();
                assert!(address.ip().is_loopback());
                let _signal = std::net::TcpStream::connect(address).unwrap();
                thread::sleep(Duration::from_secs(30));
            }
            Ok("descendant") => {
                let executable = std::env::current_exe().expect("current test executable");
                let mut command = Command::new(executable);
                command
                    .args([
                        "--exact",
                        "process::tests::process_test_child",
                        "--nocapture",
                    ])
                    .env("FOURUTOOLS_PROCESS_TEST_MODE", "hold")
                    .stdout(Stdio::inherit())
                    .stderr(Stdio::inherit());
                let _descendant = command.spawn().expect("spawn inherited-handle descendant");
                // Exit immediately, leaving only the grandchild holding the pipe writers.
                std::process::exit(0);
            }
            Ok("flood") => {
                use std::io::Write;
                let block = vec![b'z'; 32 * 1024];
                std::io::stdout().write_all(&block).expect("write stdout");
                std::io::stderr().write_all(&block).expect("write stderr");
            }
            Ok("exit") => std::process::exit(7),
            _ => {}
        }
    }

    fn helper_request(
        mode: &str,
        timeout: Duration,
        stdout_limit: usize,
        stderr_limit: usize,
    ) -> ProcessRequest {
        let executable = std::env::current_exe().expect("current test executable");
        ProcessRequest {
            executable,
            args: vec![
                "--exact".into(),
                "process::tests::process_test_child".into(),
                "--nocapture".into(),
            ],
            env: vec![("FOURUTOOLS_PROCESS_TEST_MODE".into(), mode.into())],
            timeout,
            stdout_limit,
            stderr_limit,
        }
    }
}
