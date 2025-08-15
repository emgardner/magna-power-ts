use super::common::Limit;
use super::utils::parse_f32;
use super::{QueryCmd, ScpiResult, ToScpi, WriteCmd};
use std::fmt;

pub fn voltage() -> Voltage {
    Voltage
}
pub fn current() -> Current {
    Current
}

pub struct Voltage;
impl Voltage {
    pub fn set(self, v: f32) -> VoltageSet {
        VoltageSet(v)
    } // "VOLT <v>"
    pub fn query(self) -> VoltageQuery {
        VoltageQuery(Limit::Norm)
    } // "VOLT?"
    pub fn query_min(self) -> VoltageQuery {
        VoltageQuery(Limit::Min)
    } // "VOLT? MIN"
    pub fn query_max(self) -> VoltageQuery {
        VoltageQuery(Limit::Max)
    } // "VOLT? MAX"
    pub fn triggered(self) -> VoltageTrigBuilder {
        VoltageTrigBuilder
    }
    pub fn protect(self) -> VoltageProtBuilder {
        VoltageProtBuilder
    }
}

pub struct VoltageSet(pub f32);
impl fmt::Display for VoltageSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "VOLT {}", self.0)
    }
}
impl ToScpi for VoltageSet {}
impl WriteCmd for VoltageSet {}

pub struct VoltageQuery(pub Limit);
impl fmt::Display for VoltageQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "VOLT?{}", self.0.suffix())
    }
}
impl ToScpi for VoltageQuery {}
impl QueryCmd for VoltageQuery {
    type Output = f32;
    fn parse(r: &str) -> ScpiResult<f32> {
        parse_f32(r)
    }
}

// VOLT:TRIG
pub struct VoltageTrigBuilder;
impl VoltageTrigBuilder {
    pub fn set(self, v: f32) -> VoltageTrigSet {
        VoltageTrigSet(v)
    }
    pub fn query(self) -> VoltageTrigQuery {
        VoltageTrigQuery(Limit::Norm)
    }
    pub fn query_min(self) -> VoltageTrigQuery {
        VoltageTrigQuery(Limit::Min)
    }
    pub fn query_max(self) -> VoltageTrigQuery {
        VoltageTrigQuery(Limit::Max)
    }
}
pub struct VoltageTrigSet(pub f32);
impl fmt::Display for VoltageTrigSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "VOLT:TRIG {}", self.0)
    }
}
impl ToScpi for VoltageTrigSet {}
impl WriteCmd for VoltageTrigSet {}
pub struct VoltageTrigQuery(pub Limit);
impl fmt::Display for VoltageTrigQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "VOLT:TRIG?{}", self.0.suffix())
    }
}
impl ToScpi for VoltageTrigQuery {}
impl QueryCmd for VoltageTrigQuery {
    type Output = f32;
    fn parse(r: &str) -> ScpiResult<f32> {
        parse_f32(r)
    }
}

// VOLT:PROT (OVT)
pub struct VoltageProtBuilder;
impl VoltageProtBuilder {
    pub fn set(self, v: f32) -> VoltageProtSet {
        VoltageProtSet(v)
    }
    pub fn query(self) -> VoltageProtQuery {
        VoltageProtQuery(Limit::Norm)
    }
    pub fn query_min(self) -> VoltageProtQuery {
        VoltageProtQuery(Limit::Min)
    }
    pub fn query_max(self) -> VoltageProtQuery {
        VoltageProtQuery(Limit::Max)
    }
}
pub struct VoltageProtSet(pub f32);
impl fmt::Display for VoltageProtSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "VOLT:PROT {}", self.0)
    }
}
impl ToScpi for VoltageProtSet {}
impl WriteCmd for VoltageProtSet {}
pub struct VoltageProtQuery(pub Limit);
impl fmt::Display for VoltageProtQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "VOLT:PROT?{}", self.0.suffix())
    }
}
impl ToScpi for VoltageProtQuery {}
impl QueryCmd for VoltageProtQuery {
    type Output = f32;
    fn parse(r: &str) -> ScpiResult<f32> {
        parse_f32(r)
    }
}

pub struct Current;
impl Current {
    pub fn set(self, a: f32) -> CurrentSet {
        CurrentSet(a)
    } // "CURR <a>"
    pub fn query(self) -> CurrentQuery {
        CurrentQuery(Limit::Norm)
    } // "CURR?"
    pub fn query_min(self) -> CurrentQuery {
        CurrentQuery(Limit::Min)
    } // "CURR? MIN"
    pub fn query_max(self) -> CurrentQuery {
        CurrentQuery(Limit::Max)
    } // "CURR? MAX"
    pub fn triggered(self) -> CurrentTrigBuilder {
        CurrentTrigBuilder
    }
    pub fn protect(self) -> CurrentProtBuilder {
        CurrentProtBuilder
    }
}

pub struct CurrentSet(pub f32);
impl fmt::Display for CurrentSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CURR {}", self.0)
    }
}
impl ToScpi for CurrentSet {}
impl WriteCmd for CurrentSet {}

pub struct CurrentQuery(pub Limit);
impl fmt::Display for CurrentQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CURR?{}", self.0.suffix())
    }
}
impl ToScpi for CurrentQuery {}
impl QueryCmd for CurrentQuery {
    type Output = f32;
    fn parse(r: &str) -> ScpiResult<f32> {
        parse_f32(r)
    }
}

// CURR:TRIG
pub struct CurrentTrigBuilder;
impl CurrentTrigBuilder {
    pub fn set(self, a: f32) -> CurrentTrigSet {
        CurrentTrigSet(a)
    }
    pub fn query(self) -> CurrentTrigQuery {
        CurrentTrigQuery(Limit::Norm)
    }
    pub fn query_min(self) -> CurrentTrigQuery {
        CurrentTrigQuery(Limit::Min)
    }
    pub fn query_max(self) -> CurrentTrigQuery {
        CurrentTrigQuery(Limit::Max)
    }
}
pub struct CurrentTrigSet(pub f32);
impl fmt::Display for CurrentTrigSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CURR:TRIG {}", self.0)
    }
}
impl ToScpi for CurrentTrigSet {}
impl WriteCmd for CurrentTrigSet {}
pub struct CurrentTrigQuery(pub Limit);
impl fmt::Display for CurrentTrigQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CURR:TRIG?{}", self.0.suffix())
    }
}
impl ToScpi for CurrentTrigQuery {}
impl QueryCmd for CurrentTrigQuery {
    type Output = f32;
    fn parse(r: &str) -> ScpiResult<f32> {
        parse_f32(r)
    }
}

pub struct CurrentProtBuilder;
impl CurrentProtBuilder {
    pub fn set(self, a: f32) -> CurrentProtSet {
        CurrentProtSet(a)
    }
    pub fn query(self) -> CurrentProtQuery {
        CurrentProtQuery(Limit::Norm)
    }
    pub fn query_min(self) -> CurrentProtQuery {
        CurrentProtQuery(Limit::Min)
    }
    pub fn query_max(self) -> CurrentProtQuery {
        CurrentProtQuery(Limit::Max)
    }
}
pub struct CurrentProtSet(pub f32);
impl fmt::Display for CurrentProtSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CURR:PROT {}", self.0)
    }
}
impl ToScpi for CurrentProtSet {}
impl WriteCmd for CurrentProtSet {}
pub struct CurrentProtQuery(pub Limit);
impl fmt::Display for CurrentProtQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CURR:PROT?{}", self.0.suffix())
    }
}
impl ToScpi for CurrentProtQuery {}
impl QueryCmd for CurrentProtQuery {
    type Output = f32;
    fn parse(r: &str) -> ScpiResult<f32> {
        parse_f32(r)
    }
}
