//! Sends a packet per second with an RFM12B and prints the answer.
//!
//! Wiring: SCK = GPIO4, SDI = GPIO5, nSEL = GPIO6, nIRQ = GPIO7, SDO = GPIO10.

#![no_std]
#![no_main]

use embedded_hal_bus::spi::ExclusiveDevice;
use esp_backtrace as _;
use esp_hal::delay::Delay;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig};
use esp_hal::main;
use esp_hal::spi::Mode;
use esp_hal::spi::master::{Config as SpiConfig, Spi};
use esp_hal::time::Rate;
use esp_println::println;
use rfm12b::{Band, Config, LengthCrc, Rfm12b};

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let delay = Delay::new();

    let spi = Spi::new(
        peripherals.SPI2,
        SpiConfig::default()
            .with_frequency(Rate::from_mhz(2))
            .with_mode(Mode::_0),
    )
    .expect("valid SPI config")
    .with_sck(peripherals.GPIO4)
    .with_mosi(peripherals.GPIO5)
    .with_miso(peripherals.GPIO10);
    let select = Output::new(peripherals.GPIO6, Level::High, OutputConfig::default());
    let irq = Input::new(peripherals.GPIO7, InputConfig::default());
    let spi = ExclusiveDevice::new_no_delay(spi, select).unwrap();

    let mut radio = Rfm12b::new(spi, irq, delay, Config::new(Band::Mhz433));
    radio.init().expect("RFM12B init");
    println!("RFM12B init ok");

    let mut buffer = [0; 64];

    loop {
        match radio.transmit_frame(&LengthCrc, b"ping") {
            Ok(()) => println!("sent: ping"),
            Err(error) => println!("send failed: {error}"),
        }

        match radio.receive_frame(&LengthCrc, &mut buffer, Some(500)) {
            Ok(payload) => println!("received: {}", payload.escape_ascii()),
            Err(error) => println!("receive failed: {error}"),
        }

        delay.delay_millis(1000);
    }
}
