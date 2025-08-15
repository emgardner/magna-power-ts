pub mod common;
pub mod configure;
pub mod measure;
pub mod output;
pub mod source;
pub mod status;
pub mod utils;

use std::fmt;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ScpiError {
    #[error("invalid boolean; expected 0/1 or ON/OFF, got: {0}")]
    InvalidBool(String),

    #[error("invalid float: {0}")]
    ParseFloat(#[from] std::num::ParseFloatError),

    #[error("invalid u8: {0}")]
    ParseU8(#[from] std::num::ParseIntError),

    #[error("invalid u16: {0}")]
    ParseU16(#[source] std::num::ParseIntError),

    #[error("malformed *IDN? response (need at least 4 comma-separated fields): {0}")]
    MalformedIdn(String),

    #[error("malformed SYST:ERR? response (expect \"<code>,<message>\"): {0}")]
    MalformedSystemError(String),
}

pub type ScpiResult<T> = Result<T, ScpiError>;
pub trait ToScpi: fmt::Display {}
pub trait WriteCmd: ToScpi {}
pub trait QueryCmd: ToScpi {
    type Output;
    fn parse(resp: &str) -> ScpiResult<Self::Output>;
}
