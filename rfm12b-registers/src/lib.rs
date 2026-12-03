//! # HopeRF RFM12B FSK Transceiver Commands
//!
//! A typed map of the RFM12B's command set, built on
//! [`hardware-registers`](hardware_registers)' SPI register traits.
//!
//! The RFM12B has no register addresses. Each command is one 16-bit word, sent MSB first,
//! that holds fixed bits and parameter bits. This crate maps that onto registers:
//!
//! - The register address ([`Register::COMMAND`]) holds the fixed bits of the command.
//! - The register value holds the parameter bits, at their position in the word.
//! - [`WritableRegister::command`] combines both into the word to send.
//!
//! Only [`Status`] and [`FifoRead`] can be read. To read them, send [`Register::COMMAND`] and
//! decode the word that arrives at the same time. All other registers are write-only.
//!
//! [`Default`] gives the power-on value of each register.
//!
//! ```
//! use rfm12b_registers::{Band, DataRate, Frequency, WritableRegister};
//!
//! let frequency = Frequency::from_hz(Band::Mhz433, 434_000_000).unwrap();
//! assert_eq!(frequency.command(), 0xA640);
//!
//! let rate = DataRate::from_bps(49_200).unwrap();
//! assert_eq!(rate.command(), 0xC606);
//! ```
//!
//! Page numbers refer to the HopeRF RFM12B datasheet with 41 pages.

#![no_std]
#![forbid(unsafe_code)]
// Enables the `doc_cfg` feature when the `docsrs` configuration attribute is defined.
#![cfg_attr(docsrs, feature(doc_cfg))]

/// Exports commonly used traits.
pub mod prelude {
    pub use crate::{ReadableRegister, Register, WritableRegister};
    pub use hardware_registers::sizes::R2;
    pub use hardware_registers::spi::{RegisterAddress16, SPIRegister, SPIRegister16};
    pub use hardware_registers::{FromBits, HardwareRegister, ToBits, WritableHardwareRegister};
}

/// Implements the command word and size information shared by all registers.
macro_rules! register {
    ($type:ident, $command:literal) => {
        impl $crate::prelude::HardwareRegister<$crate::prelude::R2> for $type {}

        impl hardware_registers::Register<$crate::prelude::RegisterAddress16, $crate::prelude::R2>
            for $type
        {
            type Backing = u16;

            const REGISTER_ADDRESS: $crate::prelude::RegisterAddress16 =
                $crate::prelude::RegisterAddress16::new($command);
        }

        impl $crate::prelude::SPIRegister<$crate::prelude::RegisterAddress16, $crate::prelude::R2>
            for $type
        {
        }

        impl $crate::prelude::FromBits<u16> for $type {
            #[inline]
            fn from_bits_ref(value: &u16) -> Self {
                Self::from(*value)
            }
        }

        impl $crate::Register for $type {
            const COMMAND: u16 = $command;
        }
    };
}

/// Implements a register that the host can read.
macro_rules! readable_register {
    ($type:ident, $command:literal) => {
        register!($type, $command);
        impl $crate::ReadableRegister for $type {}
    };
}

/// Implements a register that the host can write.
macro_rules! writable_register {
    ($type:ident, $command:literal) => {
        register!($type, $command);

        impl $crate::prelude::ToBits for $type {
            type Target = u16;

            #[inline]
            fn to_bits(&self) -> u16 {
                u16::from(*self)
            }
        }

        impl $crate::prelude::WritableHardwareRegister<$crate::prelude::R2> for $type {}
        impl $crate::WritableRegister for $type {}
    };
}

mod registers;
mod types;

pub use registers::*;
pub use types::*;

/// The word that triggers a software reset (page 35).
///
/// The chip ignores it while [`FifoReset::dr`] is set.
pub const SOFTWARE_RESET: u16 = 0xFE00;

/// The first byte of the two-byte synchron pattern (page 20). The chip fixes it.
pub const SYNC_BYTE_1: u8 = 0x2D;

/// An RFM12B command, modelled as a 16-bit register.
pub trait Register: prelude::SPIRegister16 + prelude::FromBits<u16> {
    /// The fixed bits of the command word.
    const COMMAND: u16;
}

/// A register that the host can read.
pub trait ReadableRegister: Register {}

/// A register that the host can write.
pub trait WritableRegister:
    Register + prelude::WritableHardwareRegister<prelude::R2> + prelude::ToBits<Target = u16>
{
    /// The command word to send: the fixed bits and the parameter bits.
    fn command(&self) -> u16 {
        Self::COMMAND | self.to_bits()
    }
}
