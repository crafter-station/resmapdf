use std::fmt;

use serde::Serialize;

pub const EXIT_OK: i32 = 0;
pub const EXIT_VERIFY_FAILED: i32 = 1;
pub const EXIT_BAD_INPUT: i32 = 2;
pub const EXIT_TARGET_UNREACHABLE: i32 = 3;
pub const EXIT_ENCRYPTED_OR_SIGNED: i32 = 4;

#[derive(Debug, Clone, Serialize)]
pub struct ErrorPayload {
    pub ok: bool,
    pub code: &'static str,
    pub exit_code: i32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<serde_json::Value>,
}

#[derive(Debug)]
pub struct ResmaError {
    pub exit_code: i32,
    pub code: &'static str,
    pub message: String,
    pub detail: Option<serde_json::Value>,
}

impl ResmaError {
    pub fn bad_input(msg: impl Into<String>) -> Self {
        Self {
            exit_code: EXIT_BAD_INPUT,
            code: "bad_input",
            message: msg.into(),
            detail: None,
        }
    }

    pub fn verify_failed(msg: impl Into<String>, detail: serde_json::Value) -> Self {
        Self {
            exit_code: EXIT_VERIFY_FAILED,
            code: "verify_failed",
            message: msg.into(),
            detail: Some(detail),
        }
    }

    pub fn target_unreachable(msg: impl Into<String>, detail: serde_json::Value) -> Self {
        Self {
            exit_code: EXIT_TARGET_UNREACHABLE,
            code: "target_unreachable",
            message: msg.into(),
            detail: Some(detail),
        }
    }

    pub fn encrypted_or_signed(code: &'static str, msg: impl Into<String>) -> Self {
        Self {
            exit_code: EXIT_ENCRYPTED_OR_SIGNED,
            code,
            message: msg.into(),
            detail: None,
        }
    }

    pub fn payload(&self) -> ErrorPayload {
        ErrorPayload {
            ok: false,
            code: self.code,
            exit_code: self.exit_code,
            message: self.message.clone(),
            detail: self.detail.clone(),
        }
    }
}

impl fmt::Display for ResmaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for ResmaError {}

pub type ResmaResult<T> = Result<T, ResmaError>;
