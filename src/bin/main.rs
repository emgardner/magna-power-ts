use magna_power_ts::DcPowerSupply;
use std::error::Error;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let host = "192.168.1.50";
    let port = 5025;
    let mut psu = DcPowerSupply::connect_default(host, port).await?;

    let idn = psu.identify().await?;
    println!(
        "Connected to: {} {} v{} ({})",
        idn.manufacturer, idn.model, idn.firmware, idn.serial
    );
    let rb = psu
        .program_and_start(5.0, 1.0, Some(5.5), Some(1.2))
        .await?;
    println!("Readback after start:");
    println!("  Voltage: {:.3} V", rb.measured_voltage);
    println!("  Current: {:.3} A", rb.measured_current);
    println!("  Output on: {}", rb.output_on);
    psu.stop_and_clear().await?;
    println!("Output stopped and faults cleared.");
    Ok(())
}
