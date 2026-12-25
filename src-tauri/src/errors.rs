use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    AdbServerUnavailable,
    AdbServerConflict,
    AdbProtocolError,
    AdbExecutableMissing,
    AdbExecutionTimedOut,
    AdbExecutionCancelled,
    AdbExecutionFailed,
    DeviceTargetStale,
    DeviceNotAuthorized,
    InternalError,
}

impl ErrorCode {
    pub fn message_key(self) -> &'static str {
        match self {
            Self::AdbServerUnavailable => "error.adbServerUnavailable",
            Self::AdbServerConflict => "error.adbServerConflict",
            Self::AdbProtocolError => "error.adbProtocolError",
            Self::AdbExecutableMissing => "error.adbExecutableMissing",
            Self::AdbExecutionTimedOut => "error.adbExecutionTimedOut",
            Self::AdbExecutionCancelled => "error.adbExecutionCancelled",
            Self::AdbExecutionFailed => "error.adbExecutionFailed",
            Self::DeviceTargetStale => "error.deviceTargetStale",
            Self::DeviceNotAuthorized => "error.deviceNotAuthorized",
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

    pub fn with_safe_detail(code: ErrorCode, detail: &'static str) -> Self {
        Self {
            code,
            message_key: code.message_key(),
            technical_detail: Some(detail.to_owned()),
        }
    }
}
