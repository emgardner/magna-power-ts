use super::utils::parse_bool_01_onoff;
use super::{QueryCmd, ScpiResult, ToScpi, WriteCmd};
use std::fmt;

pub fn output() -> Output {
    Output
}

pub struct Output;
impl Output {
    pub fn start(self) -> OutputStart {
        OutputStart
    } // "OUTP:START"
    pub fn stop(self) -> OutputStop {
        OutputStop
    } // "OUTP:STOP"
    pub fn arm(self, on: bool) -> OutputArm {
        OutputArm(on)
    } // "OUTP:ARM <ON|OFF>"
    pub fn query(self) -> OutputQuery {
        OutputQuery
    } // "OUTP?"
    pub fn clear_protection(self) -> OutputProtClear {
        OutputProtClear
    } // "OUTP:PROT:CLE"
}
pub struct OutputStart;
impl fmt::Display for OutputStart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "OUTP:START")
    }
}
impl ToScpi for OutputStart {}
impl WriteCmd for OutputStart {}
pub struct OutputStop;
impl fmt::Display for OutputStop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "OUTP:STOP")
    }
}
impl ToScpi for OutputStop {}
impl WriteCmd for OutputStop {}
pub struct OutputArm(pub bool);
impl fmt::Display for OutputArm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "OUTP:ARM {}", if self.0 { "ON" } else { "OFF" })
    }
}
impl ToScpi for OutputArm {}
impl WriteCmd for OutputArm {}
pub struct OutputProtClear;
impl fmt::Display for OutputProtClear {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "OUTP:PROT:CLE")
    }
}
impl ToScpi for OutputProtClear {}
impl WriteCmd for OutputProtClear {}
pub struct OutputQuery;
impl fmt::Display for OutputQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "OUTP?")
    }
}
impl ToScpi for OutputQuery {}
impl QueryCmd for OutputQuery {
    type Output = bool;
    fn parse(r: &str) -> ScpiResult<bool> {
        parse_bool_01_onoff(r)
    }
}
