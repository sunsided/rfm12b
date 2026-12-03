//! Sends a packet per second from one RFM12B to another. One ESP32-C3 drives both.
//!
//! The radios buffer two bytes at most, so the host must serve both at the same time. The
//! async driver makes this a single `join`.
//!
//! Wiring: both radios share SCK = GPIO4, SDI = GPIO5 and SDO = GPIO10. The sender uses
//! nSEL = GPIO6 and nIRQ = GPIO7, the receiver nSEL = GPIO3 and nIRQ = GPIO1.

#![no_std]
#![no_main]

use core::cell::RefCell;
use embassy_futures::join::join;
use embassy_futures::{block_on, yield_now};
use embedded_hal::spi::{ErrorType, Operation, SpiDevice};
use embedded_hal_bus::spi::RefCellDevice;
use esp_backtrace as _;
use esp_hal::gpio::{AnyPin, Input, InputConfig, Level, Output, OutputConfig};
use esp_hal::main;
use esp_hal::spi::Mode;
use esp_hal::spi::master::{Config as SpiConfig, Spi};
use esp_hal::time::{Duration, Instant, Rate};
use esp_println::println;
use rfm12b::asynch::Rfm12b;
use rfm12b::{Band, Config, LengthCrc};

esp_bootloader_esp_idf::esp_app_desc!();

/// Uses a blocking SPI device in async code. A transfer takes a few microseconds only.
struct BlockingSpi<T>(T);

impl<T: ErrorType> ErrorType for BlockingSpi<T> {
    type Error = T::Error;
}

impl<T: SpiDevice> embedded_hal_async::spi::SpiDevice for BlockingSpi<T> {
    async fn transaction(
        &mut self,
        operations: &mut [Operation<'_, u8>],
    ) -> Result<(), Self::Error> {
        self.0.transaction(operations)
    }
}

/// An async delay that lets other futures run while it waits.
struct YieldingDelay;

impl embedded_hal_async::delay::DelayNs for YieldingDelay {
    async fn delay_ns(&mut self, ns: u32) {
        let start = Instant::now();
        let duration = Duration::from_micros(u64::from(ns.div_ceil(1_000)));

        while start.elapsed() < duration {
            yield_now().await;
        }
    }
}

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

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
    let bus = RefCell::new(spi);

    let output = |pin: AnyPin<'static>| Output::new(pin, Level::High, OutputConfig::default());
    let input = |pin: AnyPin<'static>| Input::new(pin, InputConfig::default());
    let device = |select| BlockingSpi(RefCellDevice::new_no_delay(&bus, select).unwrap());

    // At 9.6 kbit/s, the host has 0.8 ms to serve a byte.
    let config = Config::new(Band::Mhz433)
        .with_bit_rate(9_600)
        .expect("supported bit rate");
    let mut sender = Rfm12b::new(
        device(output(peripherals.GPIO6.into())),
        input(peripherals.GPIO7.into()),
        YieldingDelay,
        config,
    );
    let mut receiver = Rfm12b::new(
        device(output(peripherals.GPIO3.into())),
        input(peripherals.GPIO1.into()),
        YieldingDelay,
        config,
    );

    block_on(async {
        sender.init().await.expect("sender init");
        receiver.init().await.expect("receiver init");
        println!("RFM12B init ok");

        let mut buffer = [0; 64];

        loop {
            // The receiver comes first, so it listens before the transmission starts.
            let (received, sent) = join(
                receiver.receive_frame(&LengthCrc, &mut buffer, Some(500)),
                sender.transmit_frame(&LengthCrc, b"ping"),
            )
            .await;

            match sent {
                Ok(()) => println!("sent: ping"),
                Err(error) => println!("send failed: {error}"),
            }

            match received {
                Ok(payload) => println!("received: {}", payload.escape_ascii()),
                Err(error) => println!("receive failed: {error}"),
            }

            embedded_hal_async::delay::DelayNs::delay_ms(&mut YieldingDelay, 1_000).await;
        }
    })
}
