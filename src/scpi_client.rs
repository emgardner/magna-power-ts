//! src/scpi/transport.rs
//! Tokio TCP transport for the SCPI core. Typed queries, timeouts, unified errors.

use crate::scpi::{QueryCmd, ScpiError, ScpiResult, ToScpi, WriteCmd};
use std::{io, time::Duration};
use thiserror::Error;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{TcpStream, tcp::OwnedReadHalf, tcp::OwnedWriteHalf},
    time::timeout,
};

#[derive(Debug, Clone)]
pub struct ScpiClientConfig {
    /// Max time allowed to write a command (including EOL).
    pub write_timeout: Duration,
    /// Max time allowed to read a response line.
    pub read_timeout: Duration,
    /// Line ending sent after each command (typical: "\n").
    pub eol: &'static str,
    /// Maximum bytes to read in a single response line (safety cap).
    pub max_read_len: usize,
}

impl Default for ScpiClientConfig {
    fn default() -> Self {
        Self {
            write_timeout: Duration::from_millis(500),
            read_timeout: Duration::from_millis(1500),
            eol: "\n",
            max_read_len: 16 * 1024,
        }
    }
}

/// Unified error type for IO + SCPI parsing.
#[derive(Debug, Error)]
pub enum TransportError {
    #[error("IO error: {0}")]
    Io(#[from] io::Error),
    #[error("write timeout")]
    WriteTimeout,
    #[error("read timeout")]
    ReadTimeout,
    #[error("UTF-8 decode error")]
    Utf8,
    #[error("response too large (>{0} bytes)")]
    ResponseTooLarge(usize),
    #[error("SCPI parse error: {0}")]
    Scpi(#[from] ScpiError),
    #[error("protocol: unexpected end of stream")]
    Eof,
}

pub type TransportResult<T> = Result<T, TransportError>;

pub struct ScpiClient {
    reader: BufReader<OwnedReadHalf>,
    writer: OwnedWriteHalf,
    cfg: ScpiClientConfig,
}

impl ScpiClient {
    pub async fn connect(host: &str, port: u16, cfg: ScpiClientConfig) -> TransportResult<Self> {
        let stream = TcpStream::connect((host, port)).await?;
        stream.set_nodelay(true)?;
        let (r, w) = stream.into_split();
        Ok(Self {
            reader: BufReader::new(r),
            writer: w,
            cfg,
        })
    }

    pub async fn connect_default(host: &str, port: u16) -> TransportResult<Self> {
        Self::connect(host, port, ScpiClientConfig::default()).await
    }

    pub async fn send<C: WriteCmd>(&mut self, cmd: C) -> TransportResult<()> {
        let line = format!("{cmd}{}", self.cfg.eol);
        timeout(
            self.cfg.write_timeout,
            self.writer.write_all(line.as_bytes()),
        )
        .await
        .map_err(|_| TransportError::WriteTimeout)??;
        Ok(())
    }

    pub async fn query_raw<C: ToScpi>(&mut self, cmd: C) -> TransportResult<String> {
        let line = format!("{cmd}{}", self.cfg.eol);
        timeout(
            self.cfg.write_timeout,
            self.writer.write_all(line.as_bytes()),
        )
        .await
        .map_err(|_| TransportError::WriteTimeout)??;

        let mut buf = Vec::with_capacity(256);
        let read_fut = async {
            loop {
                let n = self.reader.read_until(b'\n', &mut buf).await?;
                if n == 0 {
                    if buf.is_empty() {
                        return Err(TransportError::Eof);
                    } else {
                        break;
                    }
                }
                if buf.len() > self.cfg.max_read_len {
                    return Err(TransportError::ResponseTooLarge(self.cfg.max_read_len));
                }
                break;
            }
            Ok::<(), TransportError>(())
        };

        timeout(self.cfg.read_timeout, read_fut)
            .await
            .map_err(|_| TransportError::ReadTimeout)??;

        let s = std::str::from_utf8(&buf).map_err(|_| TransportError::Utf8)?;
        Ok(s.trim().to_string())
    }

    pub async fn query<C: QueryCmd>(&mut self, cmd: C) -> TransportResult<C::Output> {
        let s = self.query_raw(cmd).await?;
        let out: ScpiResult<C::Output> = C::parse(&s);
        Ok(out?)
    }
}
