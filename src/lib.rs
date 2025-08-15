pub mod scpi;
pub mod scpi_client;
use std::time::Duration;
use thiserror::Error;

use scpi::configure::configure;
use scpi::measure::measure;
use scpi::output::output;
use scpi::source::{current, voltage};
use scpi::status::status;
use scpi::status::{
    EsrBits, IdnResponse as Identification, OperationBits, QuestionableBits, StatusByte, SysError,
};

use crate::scpi_client::{ScpiClient, ScpiClientConfig, TransportError};

#[derive(Debug, Error)]
pub enum DcpsuError {
    #[error(transparent)]
    Transport(#[from] TransportError),
    #[error("instrument error {0}: {1}")]
    Instrument(i32, String),
}
pub type DcpsuResult<T> = Result<T, DcpsuError>;

/// Simple readback snapshot
#[derive(Debug, Clone)]
pub struct Readback {
    pub measured_voltage: f32,
    pub measured_current: f32,
    pub output_on: bool,
}

/// High-level DC power supply façade over the SCPI builder + transport.
/// Not Sync; use one per connection/task.
pub struct DcPowerSupply {
    client: ScpiClient,
}

impl DcPowerSupply {
    /// Connect with **1s write/read timeouts**, verify `*IDN?`, clear status, and ensure no pending errors.
    pub async fn connect_default(host: &str, port: u16) -> DcpsuResult<Self> {
        Self::connect(host, port, Duration::from_secs(1), Duration::from_secs(1)).await
    }

    /// Connect with custom timeouts, verify `*IDN?`, clear status, and ensure no pending errors.
    pub async fn connect(
        host: &str,
        port: u16,
        write_timeout: Duration,
        read_timeout: Duration,
    ) -> DcpsuResult<Self> {
        let cfg = ScpiClientConfig {
            write_timeout,
            read_timeout,
            ..Default::default()
        };
        let mut client = ScpiClient::connect(host, port, cfg).await?;

        // Verify *IDN? immediately; error if malformed/empty.
        let idn: Identification = client.query(status().idn()).await?;
        if idn.manufacturer.is_empty() || idn.model.is_empty() {
            return Err(DcpsuError::Instrument(
                -1,
                "empty *IDN? response".to_string(),
            ));
        }

        let mut psu = Self { client };

        // Clear stale status; then ensure error queue is empty.
        psu.send_checked(status().cls()).await?;
        psu.check_no_error().await?;

        Ok(psu)
    }

    /* ===== Internal helpers (every op checks SYST:ERR?) ===== */

    async fn send_checked<C>(&mut self, cmd: C) -> DcpsuResult<()>
    where
        C: scpi::WriteCmd,
    {
        self.client.send(cmd).await?;
        self.check_no_error().await
    }

    async fn query_checked<C>(&mut self, cmd: C) -> DcpsuResult<C::Output>
    where
        C: scpi::QueryCmd,
    {
        let out = self.client.query(cmd).await?;
        self.check_no_error().await?;
        Ok(out)
    }

    /// Check `SYST:ERR?` once; nonzero → error.
    async fn check_no_error(&mut self) -> DcpsuResult<()> {
        let err: SysError = self.client.query(status().system_error()).await?;
        if err.code != 0 {
            return Err(DcpsuError::Instrument(err.code, err.message));
        }
        Ok(())
    }

    /* ===== Status / System ===== */

    pub async fn identify(&mut self) -> DcpsuResult<Identification> {
        self.query_checked(status().idn()).await
    }

    pub async fn clear_status(&mut self) -> DcpsuResult<()> {
        self.send_checked(status().cls()).await
    }

    pub async fn status_byte(&mut self) -> DcpsuResult<StatusByte> {
        self.query_checked(status().stb()).await
    }

    pub async fn set_event_status_enable(&mut self, mask: u8) -> DcpsuResult<()> {
        self.send_checked(status().ese().set(mask)).await
    }
    pub async fn event_status_enable(&mut self) -> DcpsuResult<u8> {
        self.query_checked(status().ese().query()).await
    }

    pub async fn event_status_register(&mut self) -> DcpsuResult<EsrBits> {
        self.query_checked(status().esr()).await
    }

    pub async fn set_service_request_enable(&mut self, mask: u8) -> DcpsuResult<()> {
        self.send_checked(status().sre().set(mask)).await
    }
    pub async fn service_request_enable(&mut self) -> DcpsuResult<u8> {
        self.query_checked(status().sre().query()).await
    }

    /// Get one system error record directly (without the usual post-op check).
    pub async fn system_error_raw(&mut self) -> DcpsuResult<SysError> {
        let se = self.client.query(status().system_error()).await?;
        Ok(se)
    }

    pub async fn questionable_status(&mut self) -> DcpsuResult<QuestionableBits> {
        self.query_checked(status().questionable()).await
    }
    pub async fn operation_status(&mut self) -> DcpsuResult<OperationBits> {
        self.query_checked(status().operation()).await
    }

    /* ===== Configure ===== */

    pub async fn set_remote_sense(&mut self, on: bool) -> DcpsuResult<()> {
        self.send_checked(configure().remote_sense(on)).await
    }
    pub async fn set_control_internal(&mut self, on: bool) -> DcpsuResult<()> {
        self.send_checked(configure().control_internal(on)).await
    }
    pub async fn set_control_external(&mut self, on: bool) -> DcpsuResult<()> {
        self.send_checked(configure().control_external(on)).await
    }

    /* ===== Source: Voltage ===== */

    pub async fn set_voltage(&mut self, volts: f32) -> DcpsuResult<()> {
        self.send_checked(voltage().set(volts)).await
    }
    pub async fn voltage(&mut self) -> DcpsuResult<f32> {
        self.query_checked(voltage().query()).await
    }
    pub async fn voltage_min(&mut self) -> DcpsuResult<f32> {
        self.query_checked(voltage().query_min()).await
    }
    pub async fn voltage_max(&mut self) -> DcpsuResult<f32> {
        self.query_checked(voltage().query_max()).await
    }

    pub async fn set_voltage_trig(&mut self, volts: f32) -> DcpsuResult<()> {
        self.send_checked(voltage().triggered().set(volts)).await
    }
    pub async fn voltage_trig(&mut self) -> DcpsuResult<f32> {
        self.query_checked(voltage().triggered().query()).await
    }
    pub async fn voltage_trig_min(&mut self) -> DcpsuResult<f32> {
        self.query_checked(voltage().triggered().query_min()).await
    }
    pub async fn voltage_trig_max(&mut self) -> DcpsuResult<f32> {
        self.query_checked(voltage().triggered().query_max()).await
    }

    pub async fn set_voltage_protection(&mut self, volts: f32) -> DcpsuResult<()> {
        self.send_checked(voltage().protect().set(volts)).await
    }
    pub async fn voltage_protection(&mut self) -> DcpsuResult<f32> {
        self.query_checked(voltage().protect().query()).await
    }
    pub async fn voltage_protection_min(&mut self) -> DcpsuResult<f32> {
        self.query_checked(voltage().protect().query_min()).await
    }
    pub async fn voltage_protection_max(&mut self) -> DcpsuResult<f32> {
        self.query_checked(voltage().protect().query_max()).await
    }

    /* ===== Source: Current ===== */

    pub async fn set_current(&mut self, amps: f32) -> DcpsuResult<()> {
        self.send_checked(current().set(amps)).await
    }
    pub async fn current(&mut self) -> DcpsuResult<f32> {
        self.query_checked(current().query()).await
    }
    pub async fn current_min(&mut self) -> DcpsuResult<f32> {
        self.query_checked(current().query_min()).await
    }
    pub async fn current_max(&mut self) -> DcpsuResult<f32> {
        self.query_checked(current().query_max()).await
    }

    pub async fn set_current_trig(&mut self, amps: f32) -> DcpsuResult<()> {
        self.send_checked(current().triggered().set(amps)).await
    }
    pub async fn current_trig(&mut self) -> DcpsuResult<f32> {
        self.query_checked(current().triggered().query()).await
    }
    pub async fn current_trig_min(&mut self) -> DcpsuResult<f32> {
        self.query_checked(current().triggered().query_min()).await
    }
    pub async fn current_trig_max(&mut self) -> DcpsuResult<f32> {
        self.query_checked(current().triggered().query_max()).await
    }

    pub async fn set_current_protection(&mut self, amps: f32) -> DcpsuResult<()> {
        self.send_checked(current().protect().set(amps)).await
    }
    pub async fn current_protection(&mut self) -> DcpsuResult<f32> {
        self.query_checked(current().protect().query()).await
    }
    pub async fn current_protection_min(&mut self) -> DcpsuResult<f32> {
        self.query_checked(current().protect().query_min()).await
    }
    pub async fn current_protection_max(&mut self) -> DcpsuResult<f32> {
        self.query_checked(current().protect().query_max()).await
    }

    /* ===== Measure ===== */

    pub async fn measure_voltage(&mut self) -> DcpsuResult<f32> {
        self.query_checked(measure().voltage()).await
    }
    pub async fn measure_current(&mut self) -> DcpsuResult<f32> {
        self.query_checked(measure().current()).await
    }

    pub async fn readback(&mut self) -> DcpsuResult<Readback> {
        let v = self.measure_voltage().await?;
        let i = self.measure_current().await?;
        let on = self.output_state().await?;
        Ok(Readback {
            measured_voltage: v,
            measured_current: i,
            output_on: on,
        })
    }

    /* ===== Output ===== */

    pub async fn output_start(&mut self) -> DcpsuResult<()> {
        self.send_checked(output().start()).await
    }
    pub async fn output_stop(&mut self) -> DcpsuResult<()> {
        self.send_checked(output().stop()).await
    }
    pub async fn output_arm(&mut self, on: bool) -> DcpsuResult<()> {
        self.send_checked(output().arm(on)).await
    }
    pub async fn clear_protection(&mut self) -> DcpsuResult<()> {
        self.send_checked(output().clear_protection()).await
    }
    pub async fn output_state(&mut self) -> DcpsuResult<bool> {
        self.query_checked(output().query()).await
    }

    /* ===== Utilities ===== */

    /// Program V/I (and optional protections), start output, and return readback.
    pub async fn program_and_start(
        &mut self,
        volts: f32,
        amps: f32,
        ovt: Option<f32>,
        oct: Option<f32>,
    ) -> DcpsuResult<Readback> {
        self.set_voltage(volts).await?;
        self.set_current(amps).await?;
        if let Some(vp) = ovt {
            self.set_voltage_protection(vp).await?;
        }
        if let Some(ip) = oct {
            self.set_current_protection(ip).await?;
        }
        self.output_start().await?;
        self.readback().await
    }

    /// Stop output and clear any soft faults.
    pub async fn stop_and_clear(&mut self) -> DcpsuResult<()> {
        self.output_stop().await?;
        self.clear_protection().await
    }

    /// Access to the underlying transport for advanced scenarios.
    pub fn client_mut(&mut self) -> &mut ScpiClient {
        &mut self.client
    }
}
