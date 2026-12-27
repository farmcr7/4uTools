use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    AdbServerUnavailable,
    AdbServerConflict,
    AdbProtocolError,
    AdbExecutionTimedOut,
    DeviceTargetStale,
    InternalError,
}

impl ErrorCode {
    pub fn message_key(self) -> &'static str {
        match self {
            Self::AdbServerUnavailable => "error.adbServerUnavailable",
            Self::AdbServerConflict => "error.adbServerConflict",
            Self::AdbProtocolError => "error.adbProtocolError",
            Self::AdbExecutionTimedOut => "error.adbExecutionTimedOut",
            Self::DeviceTargetStale => "error.deviceTargetStale",
            Self::InternalError => "error.internal",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppError {
    pub code: ErrorCode,
    pub message_key: &'static str,
    pub technical_detail: Option<String>,
}

impl AppError {
    pub fn new(code: ErrorCode) -> Self {
        Self {
            code,
            message_key: code.message_key(),
            technical_detail: None,
        }
    }
}
