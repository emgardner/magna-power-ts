use std::fmt;

use super::utils::{parse_u8, parse_u16};
use super::{QueryCmd, ScpiError, ScpiResult, ToScpi, WriteCmd};

pub fn status() -> Status {
    Status
}

pub struct Status;
impl Status {
    pub fn idn(self) -> Idn {
        Idn
    } // "*IDN?"
    pub fn cls(self) -> Cls {
        Cls
    } // "*CLS"
    pub fn stb(self) -> Stb {
        Stb
    } // "*STB?"
    pub fn ese(self) -> EseNamespace {
        EseNamespace
    } // "*ESE <mask>", "*ESE?"
    pub fn esr(self) -> Esr {
        Esr
    } // "*ESR?"
    pub fn sre(self) -> SreNamespace {
        SreNamespace
    } // "*SRE <mask>", "*SRE?"
    pub fn system_error(self) -> SystemError {
        SystemError
    } // "SYST:ERR?"
    pub fn questionable(self) -> Questionable {
        Questionable
    } // "STAT:QUES:COND?"
    pub fn operation(self) -> Operation {
        Operation
    } // "STAT:OPER:COND?"
}

// *IDN?
pub struct Idn;
impl fmt::Display for Idn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "*IDN?")
    }
}
impl ToScpi for Idn {}
impl QueryCmd for Idn {
    type Output = IdnResponse;
    fn parse(resp: &str) -> ScpiResult<Self::Output> {
        IdnResponse::from_scpi(resp)
    }
}

#[derive(Debug, Clone)]
pub struct IdnResponse {
    pub manufacturer: String,
    pub model: String,
    pub serial: String,
    pub firmware: String,
    pub raw: String,
}
impl IdnResponse {
    fn from_scpi(s: &str) -> ScpiResult<Self> {
        let raw = s.trim().to_string();
        let parts: Vec<_> = raw.split(',').map(|p| p.trim().to_string()).collect();
        if parts.len() < 4 {
            return Err(ScpiError::MalformedIdn(raw));
        }
        Ok(Self {
            manufacturer: parts[0].clone(),
            model: parts[1].clone(),
            serial: parts[2].clone(),
            firmware: parts[3].clone(),
            raw,
        })
    }
}

// *CLS
pub struct Cls;
impl fmt::Display for Cls {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "*CLS")
    }
}
impl ToScpi for Cls {}
impl WriteCmd for Cls {}

// *STB?
pub struct Stb;
impl fmt::Display for Stb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "*STB?")
    }
}
impl ToScpi for Stb {}
impl QueryCmd for Stb {
    type Output = StatusByte;
    fn parse(r: &str) -> ScpiResult<StatusByte> {
        Ok(StatusByte(parse_u8(r)?))
    }
}
#[derive(Debug, Copy, Clone)]
pub struct StatusByte(pub u8);
impl StatusByte {
    pub fn raw(self) -> u8 {
        self.0
    }
    pub fn bit(self, n: u8) -> bool {
        self.0 & (1 << n) != 0
    }
    pub fn message_available(self) -> bool {
        self.bit(4)
    }
    pub fn event_status(self) -> bool {
        self.bit(5)
    }
    pub fn request_service(self) -> bool {
        self.bit(6)
    }
}

// *ESE (Standard Event Enable)
pub struct EseNamespace;
impl EseNamespace {
    pub fn set(self, mask: u8) -> EseSet {
        EseSet(mask)
    } // "*ESE <mask>"
    pub fn query(self) -> EseQuery {
        EseQuery
    } // "*ESE?"
}
pub struct EseSet(pub u8);
impl fmt::Display for EseSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "*ESE {}", self.0)
    }
}
impl ToScpi for EseSet {}
impl WriteCmd for EseSet {}
pub struct EseQuery;
impl fmt::Display for EseQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "*ESE?")
    }
}
impl ToScpi for EseQuery {}
impl QueryCmd for EseQuery {
    type Output = u8;
    fn parse(r: &str) -> ScpiResult<u8> {
        parse_u8(r)
    }
}

// *ESR? (read & clear)
pub struct Esr;
impl fmt::Display for Esr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "*ESR?")
    }
}
impl ToScpi for Esr {}
impl QueryCmd for Esr {
    type Output = EsrBits;
    fn parse(r: &str) -> ScpiResult<EsrBits> {
        Ok(EsrBits(parse_u8(r)?))
    }
}
#[derive(Debug, Copy, Clone)]
pub struct EsrBits(pub u8);
impl EsrBits {
    pub fn raw(self) -> u8 {
        self.0
    }
    pub fn bit(self, n: u8) -> bool {
        self.0 & (1 << n) != 0
    }
    // Common IEEE-488.2 mapping (adjust if your instrument differs):
    pub fn opc(self) -> bool {
        self.bit(0)
    } // Operation Complete
    pub fn rqc(self) -> bool {
        self.bit(1)
    } // Request Control (rare)
    pub fn qye(self) -> bool {
        self.bit(2)
    } // Query Error
    pub fn dde(self) -> bool {
        self.bit(3)
    } // Device Dependent Error
    pub fn exe(self) -> bool {
        self.bit(4)
    } // Execution Error
    pub fn cme(self) -> bool {
        self.bit(5)
    } // Command Error
    pub fn urq(self) -> bool {
        self.bit(6)
    } // User Request
    pub fn pon(self) -> bool {
        self.bit(7)
    } // Power On
}

// *SRE (Service Request Enable)
pub struct SreNamespace;
impl SreNamespace {
    pub fn set(self, mask: u8) -> SreSet {
        SreSet(mask)
    } // "*SRE <mask>"
    pub fn query(self) -> SreQuery {
        SreQuery
    } // "*SRE?"
}
pub struct SreSet(pub u8);
impl fmt::Display for SreSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "*SRE {}", self.0)
    }
}
impl ToScpi for SreSet {}
impl WriteCmd for SreSet {}
pub struct SreQuery;
impl fmt::Display for SreQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "*SRE?")
    }
}
impl ToScpi for SreQuery {}
impl QueryCmd for SreQuery {
    type Output = u8;
    fn parse(r: &str) -> ScpiResult<u8> {
        parse_u8(r)
    }
}

// SYST:ERR? → "<code>,<message>"
pub struct SystemError;
impl fmt::Display for SystemError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SYST:ERR?")
    }
}
impl ToScpi for SystemError {}
impl QueryCmd for SystemError {
    type Output = SysError;
    fn parse(resp: &str) -> ScpiResult<SysError> {
        let trimmed = resp.trim();
        let mut it = trimmed.splitn(2, ',');
        let code_str = it
            .next()
            .ok_or_else(|| ScpiError::MalformedSystemError(trimmed.to_string()))?
            .trim();
        let msg = it
            .next()
            .ok_or_else(|| ScpiError::MalformedSystemError(trimmed.to_string()))?
            .trim()
            .trim_matches('"')
            .to_string();
        let code = code_str
            .parse::<i32>()
            .map_err(|_| ScpiError::MalformedSystemError(trimmed.to_string()))?;
        Ok(SysError {
            code,
            message: msg,
            raw: trimmed.to_string(),
        })
    }
}
#[derive(Debug, Clone)]
pub struct SysError {
    pub code: i32,
    pub message: String,
    pub raw: String,
}
impl SysError {
    pub fn is_ok(&self) -> bool {
        self.code == 0
    }
}

// STAT:QUES:COND?
pub struct Questionable;
impl fmt::Display for Questionable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "STAT:QUES:COND?")
    }
}
impl ToScpi for Questionable {}
impl QueryCmd for Questionable {
    type Output = QuestionableBits;
    fn parse(r: &str) -> ScpiResult<QuestionableBits> {
        Ok(QuestionableBits(parse_u16(r)?))
    }
}
#[derive(Debug, Copy, Clone)]
pub struct QuestionableBits(pub u16);
impl QuestionableBits {
    pub fn raw(self) -> u16 {
        self.0
    }
    pub fn bit(self, n: u8) -> bool {
        self.0 & (1u16 << n) != 0
    }
    // Add named helpers once you map Magna's bits of interest.
}

// STAT:OPER:COND?
pub struct Operation;
impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "STAT:OPER:COND?")
    }
}
impl ToScpi for Operation {}
impl QueryCmd for Operation {
    type Output = OperationBits;
    fn parse(r: &str) -> ScpiResult<OperationBits> {
        Ok(OperationBits(parse_u16(r)?))
    }
}
#[derive(Debug, Copy, Clone)]
pub struct OperationBits(pub u16);
impl OperationBits {
    pub fn raw(self) -> u16 {
        self.0
    }
    pub fn bit(self, n: u8) -> bool {
        self.0 & (1u16 << n) != 0
    }
}
