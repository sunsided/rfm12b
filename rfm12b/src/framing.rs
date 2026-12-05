//! Packet formats.
//!
//! The RFM12B has no packet engine. A [`Framing`] turns packets into bytes and back. It
//! performs no I/O, so one implementation serves the blocking and the async driver.

mod jeelib;
mod length_crc;

pub use jeelib::{Header, JeeLib, JeePacket};
pub use length_crc::LengthCrc;

/// A packet format.
///
/// [`LengthCrc`] and [`JeeLib`] implement it. Implement it for your own protocol to use that
/// with `transmit_frame` and `receive_frame`:
///
/// ```
/// use rfm12b::{FrameError, Framing};
///
/// /// Packets of exactly four bytes, without a checksum.
/// struct FourBytes;
///
/// impl Framing for FourBytes {
///     type Packet<'a> = &'a [u8; 4];
///
///     fn encode<'a>(
///         &'a self,
///         packet: &'a [u8; 4],
///     ) -> Result<impl Iterator<Item = u8> + 'a, FrameError> {
///         Ok(packet.iter().copied())
///     }
///
///     fn frame_len(&self, _received: &[u8]) -> Result<Option<usize>, FrameError> {
///         Ok(Some(4))
///     }
///
///     fn decode<'a>(&self, frame: &'a [u8]) -> Result<&'a [u8; 4], FrameError> {
///         frame.try_into().map_err(|_| FrameError::Malformed)
///     }
/// }
/// ```
pub trait Framing {
    /// What the format transports.
    type Packet<'a>;

    /// Encodes a packet into the bytes that follow the synchron pattern.
    ///
    /// The driver takes the bytes one by one during the transmission, so the iterator must be
    /// fast. Compute checksums before.
    ///
    /// # Errors
    /// Returns an error if the format cannot hold the packet.
    fn encode<'a>(
        &'a self,
        packet: Self::Packet<'a>,
    ) -> Result<impl Iterator<Item = u8> + 'a, FrameError>;

    /// The total length of the frame, or `None` if `received` does not determine it yet.
    ///
    /// The driver calls this before each byte, first with an empty slice.
    ///
    /// # Errors
    /// Returns an error if no valid frame starts with `received`. This ends the reception.
    fn frame_len(&self, received: &[u8]) -> Result<Option<usize>, FrameError>;

    /// Decodes a complete frame.
    ///
    /// # Errors
    /// Returns an error if the frame is damaged.
    fn decode<'a>(&self, frame: &'a [u8]) -> Result<Self::Packet<'a>, FrameError>;
}

/// A framing error.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[non_exhaustive]
pub enum FrameError {
    /// The payload is longer than the format allows.
    PayloadTooLong,
    /// The frame is longer than the receive buffer.
    BufferTooSmall,
    /// The checksum does not match.
    Checksum,
    /// The frame does not follow the format.
    Malformed,
}

impl core::fmt::Display for FrameError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::PayloadTooLong => "the payload is too long for the packet format",
            Self::BufferTooSmall => "the frame does not fit into the receive buffer",
            Self::Checksum => "the checksum does not match",
            Self::Malformed => "the frame does not follow the packet format",
        })
    }
}

impl core::error::Error for FrameError {}

/// The initial value of [`crc16`].
const CRC_INIT: u16 = 0xFFFF;

/// Updates a CRC-16 with the reflected polynomial `A001h`.
///
/// A frame followed by its CRC, low byte first, has the CRC `0`.
fn crc16(crc: u16, bytes: &[u8]) -> u16 {
    bytes.iter().fold(crc, |crc, &byte| {
        (0..8_u8).fold(crc ^ u16::from(byte), |crc, _| {
            let feedback = if crc & 1 == 1 { 0xA001_u16 } else { 0 };
            (crc >> 1_u32) ^ feedback
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_check_value() {
        assert_eq!(crc16(CRC_INIT, b"123456789"), 0x4B37);
        assert_eq!(crc16(CRC_INIT, b"123456789\x37\x4B"), 0);
    }
}
