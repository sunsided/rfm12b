//! # HopeRF RFM12B FSK Transceiver Commands
//!
//! A typed map of the RFM12B's command set, built on
//! [`hardware-commands`](hardware_commands).
//!
//! The RFM12B has no registers. Each command is one 16-bit word, sent MSB first, that holds
//! fixed bits and parameter bits:
//!
//! - [`Command::OPCODE`] holds the fixed bits of the command.
//! - The command's value ([`ToBits`]) holds the parameter bits, at their position in the word.
//! - [`CommandWord::word`] combines both into the word to send.
//!
//! Only [`Status`] and [`FifoRead`] answer: they implement [`Query`]. To read them, send
//! [`Command::OPCODE`] and decode the word that arrives at the same time with
//! [`Query::decode`]. All other commands are write-only.
//!
//! [`Default`] gives the power-on value of each command.
//!
//! ```
//! use rfm12b_commands::{Band, CommandWord, DataRate, Frequency};
//!
//! let frequency = Frequency::from_hz(Band::Mhz433, 434_000_000).unwrap();
//! assert_eq!(frequency.word(), 0xA640);
//!
//! let rate = DataRate::from_bps(49_200).unwrap();
//! assert_eq!(rate.word(), 0xC606);
//! ```
//!
//! Page numbers refer to the HopeRF RFM12B datasheet with 41 pages.

#![no_std]
#![forbid(unsafe_code)]
// Enables the `doc_cfg` feature when the `docsrs` configuration attribute is defined.
#![cfg_attr(docsrs, feature(doc_cfg))]

/// Doctests for the code examples in README.md (not part of the API).
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme_doctests {}

pub use hardware_commands::{Command, FromBits, Query, ToBits, TryFromBits};

/// Exports commonly used traits.
pub mod prelude {
    pub use crate::CommandWord;
    pub use hardware_commands::{Command, FromBits, Query, ToBits, TryFromBits};
}

/// Implements a write-only command: its fixed bits, and its fields as parameter bits.
///
/// `$parameters` masks the bits that belong to fields. A value built from a raw word may carry
/// set padding bits; the mask keeps them out of the fixed bits of the word.
macro_rules! command {
    ($type:ident, $opcode:literal, $parameters:literal) => {
        opcode!($type, $opcode);

        const _: () = assert!(
            u16::count_ones($opcode & $parameters) == 0,
            "fixed bits overlap parameter bits"
        );

        impl $crate::ToBits for $type {
            type Target = u16;

            #[inline]
            fn to_bits(&self) -> u16 {
                u16::from(*self) & $parameters
            }
        }
    };
}

/// Implements a command that the chip answers with a word of the same type.
macro_rules! query {
    ($type:ident, $opcode:literal) => {
        opcode!($type, $opcode);

        impl $crate::Query for $type {
            type Raw = u16;
            type Response = Self;
        }
    };
}

/// Implements the fixed bits of a command and the decoding of its word.
macro_rules! opcode {
    ($type:ident, $opcode:literal) => {
        impl $crate::Command for $type {
            type Opcode = u16;

            const OPCODE: u16 = $opcode;
        }

        impl $crate::FromBits<u16> for $type {
            #[inline]
            fn from_bits_ref(value: &u16) -> Self {
                Self::from(*value)
            }
        }
    };
}

mod commands;
mod types;
#[cfg(kani)]
mod verification;

pub use commands::*;
pub use types::*;

/// The word that triggers a software reset (page 35).
///
/// The chip ignores it while [`FifoReset::dr`] is set.
pub const SOFTWARE_RESET: u16 = 0xFE00;

/// The first byte of the two-byte synchron pattern (page 20). The chip fixes it.
pub const SYNC_BYTE_1: u8 = 0x2D;

/// A command that the host sends as one 16-bit word.
///
/// Implemented for every [`Command`] with a `u16` opcode whose parameters encode to `u16`.
pub trait CommandWord: Command<Opcode = u16> + ToBits<Target = u16> {
    /// The word to send: the fixed bits and the parameter bits.
    #[inline]
    fn word(&self) -> u16 {
        Self::OPCODE | self.to_bits()
    }
}

impl<T> CommandWord for T where T: Command<Opcode = u16> + ToBits<Target = u16> {}
