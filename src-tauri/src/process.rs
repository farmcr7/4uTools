use std::{
    ffi::OsString,
    io::{self, Read},
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};

const READ_CHUNK_BYTES: usize = 8 * 1024;
const POLL_INTERVAL: Duration = Duration::from_millis(15);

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

#[derive(Debug)]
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessFailureKind {
    ExecutableMissing,
    PermissionDenied,
    SpawnFailed,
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
        let mut child = Command::new(&request.executable)
            .args(&request.args)
            .envs(request.env.iter().cloned())
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| ProcessFailure {
                kind: match error.kind() {
                    io::ErrorKind::NotFound => ProcessFailureKind::ExecutableMissing,
                    io::ErrorKind::PermissionDenied => ProcessFailureKind::PermissionDenied,
                    _ => ProcessFailureKind::SpawnFailed,
                },
            })?;

        let Some(stdout) = child.stdout.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(ProcessFailure {
                kind: ProcessFailureKind::CaptureFailed,
            });
        };
        let Some(stderr) = child.stderr.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err(ProcessFailure {
                kind: ProcessFailureKind::CaptureFailed,
            });
        };
        let stdout_limit = request.stdout_limit;
        let stderr_limit = request.stderr_limit;
        let stdout_reader = thread::spawn(move || read_bounded(stdout, stdout_limit));
        let stderr_reader = thread::spawn(move || read_bounded(stderr, stderr_limit));
        let deadline = Instant::now() + request.timeout;

        let (termination, status) = loop {
            if cancellation.is_cancelled() {
                let _ = child.kill();
                break (
                    ProcessTermination::Cancelled,
                    child.wait().map_err(|_| ProcessFailure {
                        kind: ProcessFailureKind::WaitFailed,
                    })?,
                );
            }
            match child.try_wait() {
                Ok(Some(status)) => break (ProcessTermination::Exited, status),
                Ok(None) if Instant::now() >= deadline => {
                    let _ = child.kill();
                    break (
                        ProcessTermination::TimedOut,
                        child.wait().map_err(|_| ProcessFailure {
                            kind: ProcessFailureKind::WaitFailed,
                        })?,
                    );
                }
                Ok(None) => thread::sleep(POLL_INTERVAL),
                Err(_) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(ProcessFailure {
                        kind: ProcessFailureKind::WaitFailed,
                    });
                }
            }
        };

        let stdout = stdout_reader
            .join()
            .map_err(|_| ProcessFailure {
                kind: ProcessFailureKind::CaptureFailed,
            })?
            .map_err(|_| ProcessFailure {
                kind: ProcessFailureKind::CaptureFailed,
            })?;
        let stderr = stderr_reader
            .join()
            .map_err(|_| ProcessFailure {
                kind: ProcessFailureKind::CaptureFailed,
            })?
            .map_err(|_| ProcessFailure {
                kind: ProcessFailureKind::CaptureFailed,
            })?;

        Ok(ProcessOutcome {
            termination,
            exit_code: status.code(),
            stdout,
            stderr,
        })
    }
}

fn read_bounded<R: Read>(mut reader: R, limit: usize) -> io::Result<BoundedStream> {
    let mut retained = Vec::with_capacity(limit.min(READ_CHUNK_BYTES));
    let mut truncated = false;
    let mut chunk = [0_u8; READ_CHUNK_BYTES];
    loop {
        let count = reader.read(&mut chunk)?;
        if count == 0 {
            break;
        }
        let available = limit.saturating_sub(retained.len());
        let keep = count.min(available);
        retained.extend_from_slice(&chunk[..keep]);
        truncated |= keep < count;
    }
    Ok(BoundedStream {
        bytes: retained,
        truncated,
    })
}

pub fn successful_exit(outcome: &ProcessOutcome) -> bool {
    outcome.termination == ProcessTermination::Exited && outcome.exit_code == Some(0)
}

pub fn safe_process_error(kind: ProcessFailureKind) -> &'static str {
    match kind {
        ProcessFailureKind::ExecutableMissing => "process executable was not found",
        ProcessFailureKind::PermissionDenied => "process executable permission was denied",
        ProcessFailureKind::SpawnFailed => "process could not be started",
        ProcessFailureKind::WaitFailed => "process completion could not be observed",
        ProcessFailureKind::CaptureFailed => "process output could not be safely captured",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::Cursor, sync::mpsc, time::Duration};

    #[test]
    fn bounded_reader_keeps_limit_and_drains_excess() {
        let input = vec![b'x'; 100_000];
        let output = read_bounded(Cursor::new(input), 128).expect("read bounded output");
        assert_eq!(output.bytes.len(), 128);
        assert!(output.truncated);
    }

    #[test]
    fn process_timeout_kills_child_and_bounds_output() {
        let request = helper_request("sleep", Duration::from_millis(80), 64, 64);
        let result = ProcessRunner
            .run(request, &CancellationToken::default())
            .expect("execute helper");
        assert_eq!(result.termination, ProcessTermination::TimedOut);
        assert!(result.stdout.bytes.len() <= 64);
        assert!(result.stderr.bytes.len() <= 64);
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
    fn process_cancellation_kills_child() {
        let cancellation = CancellationToken::default();
        let child_token = cancellation.clone();
        let (tx, rx) = mpsc::channel();
        let worker = thread::spawn(move || {
            let result = ProcessRunner.run(
                helper_request("sleep", Duration::from_secs(5), 64, 64),
                &child_token,
            );
            tx.send(result.map(|outcome| outcome.termination))
                .expect("send process result");
        });
        thread::sleep(Duration::from_millis(80));
        cancellation.cancel();
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(2))
                .expect("cancelled process returned")
                .expect("process ran"),
            ProcessTermination::Cancelled
        );
        worker.join().expect("join worker");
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
        assert!(result.stdout.truncated);
        assert!(result.stderr.truncated);
        assert!(result.stdout.bytes.len() <= 128);
        assert!(result.stderr.bytes.len() <= 128);
    }

    #[test]
    fn process_test_child() {
        match std::env::var("FOURUTOOLS_PROCESS_TEST_MODE").as_deref() {
            Ok("sleep") => thread::sleep(Duration::from_secs(10)),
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
