use std::fmt;

use super::utils::parse_f32;
use super::{QueryCmd, ScpiResult, ToScpi};

pub fn measure() -> Measure {
    Measure
}

pub struct Measure;
impl Measure {
    pub fn voltage(self) -> MeasVoltage {
        MeasVoltage
    }
    pub fn current(self) -> MeasCurrent {
        MeasCurrent
    }
}

pub struct MeasVoltage;
impl fmt::Display for MeasVoltage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MEAS:VOLT?")
    }
}
impl ToScpi for MeasVoltage {}
impl QueryCmd for MeasVoltage {
    type Output = f32;
    fn parse(r: &str) -> ScpiResult<f32> {
        parse_f32(r)
    }
}

pub struct MeasCurrent;
impl fmt::Display for MeasCurrent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MEAS:CURR?")
    }
}
impl ToScpi for MeasCurrent {}
impl QueryCmd for MeasCurrent {
    type Output = f32;
    fn parse(r: &str) -> ScpiResult<f32> {
        parse_f32(r)
    }
}
