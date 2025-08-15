use super::{ScpiError, ScpiResult};

pub fn head_token(s: &str) -> &str {
    // Many instruments return "1.234\n", " 1.234 \r\n", or "1.234,OK"
    s.split(|c| c == ',' || c == ';').next().unwrap_or(s).trim()
}
pub fn parse_f32(s: &str) -> ScpiResult<f32> {
    Ok(head_token(s).parse::<f32>()?)
}
pub fn parse_u8(s: &str) -> ScpiResult<u8> {
    Ok(head_token(s).parse::<u8>()?)
}
pub fn parse_u16(s: &str) -> ScpiResult<u16> {
    head_token(s).parse::<u16>().map_err(ScpiError::ParseU16)
}
pub fn parse_bool_01_onoff(s: &str) -> ScpiResult<bool> {
    match head_token(s).to_ascii_uppercase().as_str() {
        "1" | "ON" => Ok(true),
        "0" | "OFF" => Ok(false),
        other => Err(ScpiError::InvalidBool(other.to_string())),
    }
}
