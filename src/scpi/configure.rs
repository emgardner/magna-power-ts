use super::{ToScpi, WriteCmd};
use std::fmt;

pub fn configure() -> Configure {
    Configure
}

pub struct Configure;
impl Configure {
    pub fn remote_sense(self, on: bool) -> ConfRemoteSense {
        ConfRemoteSense(on)
    } // "CONF:REM:SENS <ON|OFF>"
    pub fn control_internal(self, on: bool) -> ConfInternal {
        ConfInternal(on)
    } // "CONF:CONT:INT <ON|OFF>"
    pub fn control_external(self, on: bool) -> ConfExternal {
        ConfExternal(on)
    } // "CONF:CONT:EXT <ON|OFF>"
}
pub struct ConfRemoteSense(pub bool);
impl fmt::Display for ConfRemoteSense {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CONF:REM:SENS {}", if self.0 { "ON" } else { "OFF" })
    }
}
impl ToScpi for ConfRemoteSense {}
impl WriteCmd for ConfRemoteSense {}
pub struct ConfInternal(pub bool);
impl fmt::Display for ConfInternal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CONF:CONT:INT {}", if self.0 { "ON" } else { "OFF" })
    }
}
impl ToScpi for ConfInternal {}
impl WriteCmd for ConfInternal {}
pub struct ConfExternal(pub bool);
impl fmt::Display for ConfExternal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CONF:CONT:EXT {}", if self.0 { "ON" } else { "OFF" })
    }
}
impl ToScpi for ConfExternal {}
impl WriteCmd for ConfExternal {}
