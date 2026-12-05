//! # HopeRF RFM12B FSK transceiver driver
//!
//! A `no_std` driver for the RFM12B on [`embedded-hal`] 1.0. Enable the `async` feature for an
//! equivalent driver on [`embedded-hal-async`] in [`asynch`].
//!
//! ## Example
//!
//! ```
//! # use core::cell::RefCell;
//! # use rfm12b_sim::{FakeDelay, FakeIrq, FakeSpi, Rfm12bModel};
//! use rfm12b::{Band, Config, LengthCrc, Rfm12b};
//! # let model = RefCell::new(Rfm12bModel::new());
//! # let (spi, irq, delay) = (FakeSpi::new(&model), FakeIrq::new(&model), FakeDelay::new(&model));
//!
//! let mut radio = Rfm12b::new(spi, irq, delay, Config::new(Band::Mhz433));
//! radio.init()?;
//! radio.transmit_frame(&LengthCrc, b"ping")?;
//! # let echo = model.borrow().transmitted().to_vec();
//! # model.borrow_mut().inject(&echo);
//!
//! // Wait up to one second for the answer.
//! let mut buffer = [0; 64];
//! let answer = radio.receive_frame(&LengthCrc, &mut buffer, Some(1_000))?;
//! assert_eq!(answer, b"ping");
//! # Ok::<(), rfm12b::Error<embedded_hal::spi::ErrorKind, core::convert::Infallible>>(())
//! ```
//!
//! ## Packet formats
//!
//! The radio only adds and detects a preamble and a synchron pattern. `transmit` and `receive`
//! transfer the raw bytes after the pattern. `transmit_frame` and `receive_frame` use a packet
//! format on top:
//!
//! - [`LengthCrc`]: a length byte, the payload and a CRC-16.
//! - [`JeeLib`]: compatible with the RF12 driver of JeeLib.
//! - Your own format: implement [`Framing`].
//!
//! ## Wiring
//!
//! Connect `SDI`, `SDO`, `SCK`, `nSEL` and `nIRQ`. Use SPI mode 0 with at most 2.5 MHz, the
//! limit for reads of the RX FIFO. Leave `nFFS` (`FSK`/`DATA`) high or open.
//!
//! The radio buffers two bytes at most. The host must serve each byte in time: 162 µs per byte
//! at the default bit rate. Higher priority interrupts can cause [`Error::Underrun`] and
//! [`Error::Overflow`].
//!
//! [`embedded-hal`]: https://crates.io/crates/embedded-hal
//! [`embedded-hal-async`]: https://crates.io/crates/embedded-hal-async

#![no_std]
#![forbid(unsafe_code)]
// Enables the `doc_cfg` feature when the `docsrs` configuration attribute is defined.
#![cfg_attr(docsrs, feature(doc_cfg))]

/// Doctests for the code examples in README.md (not part of the API).
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme_doctests {}

#[cfg(feature = "async")]
#[cfg_attr(docsrs, doc(cfg(feature = "async")))]
pub mod asynch;
mod blocking;
mod config;
mod driver;
mod framing;

pub use blocking::Rfm12b;
pub use config::Config;
pub use framing::{FrameError, Framing, Header, JeeLib, JeePacket, LengthCrc};
pub use rfm12b_commands as commands;
pub use rfm12b_commands::{Band, Bandwidth, OutputPower};

/// The longest power-on reset, in milliseconds (datasheet page 11).
const POWER_ON_MS: u32 = 100;

/// The longest wait between two bytes, in milliseconds.
///
/// One byte lasts 24 ms at the lowest bit rate, and the oscillator starts within 7 ms.
const BYTE_TIMEOUT_MS: u32 = 50;

/// The number of status reads without the expected result that the driver accepts in a row.
const MAX_SPURIOUS: u32 = 8;

/// The preamble byte. The radio sends two of them by itself.
const PREAMBLE: u8 = 0xAA;

/// A driver error.
///
/// `S` is the error of the SPI device, `I` the error of the `nIRQ` pin.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Error<S, I> {
    /// The SPI device failed.
    Spi(S),
    /// The `nIRQ` pin failed.
    Irq(I),
    /// The radio did not signal an event in time.
    Timeout,
    /// The host did not provide the next byte in time.
    Underrun,
    /// The host did not read the received bytes in time.
    Overflow,
    /// The radio went through a reset and lost its settings. Call `init` again.
    Reset,
    /// `nIRQ` is low without an event, or the reset event does not clear. Check the wiring.
    Unresponsive,
    /// The packet does not match its format.
    Frame(FrameError),
}

impl<S: core::fmt::Debug, I: core::fmt::Debug> core::fmt::Display for Error<S, I> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Spi(error) => write!(f, "the SPI device failed: {error:?}"),
            Self::Irq(error) => write!(f, "the nIRQ pin failed: {error:?}"),
            Self::Timeout => f.write_str("the radio did not signal an event in time"),
            Self::Underrun => f.write_str("the host did not provide the next byte in time"),
            Self::Overflow => f.write_str("the host did not read the received bytes in time"),
            Self::Reset => f.write_str("the radio went through a reset"),
            Self::Unresponsive => f.write_str("the radio does not respond properly"),
            Self::Frame(error) => error.fmt(f),
        }
    }
}

impl<S: core::fmt::Debug, I: core::fmt::Debug> core::error::Error for Error<S, I> {}
