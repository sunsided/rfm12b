//! Length byte, payload and CRC-16.

use super::{CRC_INIT, FrameError, Framing, crc16};

/// A minimal format: a length byte, up to 255 bytes of payload, and a CRC-16.
///
/// The CRC covers the length and the payload. Its low byte comes first. The receive buffer
/// needs [`Self::OVERHEAD`] bytes in addition to the payload.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub struct LengthCrc;

impl LengthCrc {
    /// The number of bytes that the format adds to the payload.
    pub const OVERHEAD: usize = 3;
}

impl Framing for LengthCrc {
    type Packet<'a> = &'a [u8];

    fn encode<'a>(&'a self, packet: &'a [u8]) -> Result<impl Iterator<Item = u8> + 'a, FrameError> {
        let len = u8::try_from(packet.len()).map_err(|_| FrameError::PayloadTooLong)?;
        let crc = crc16(crc16(CRC_INIT, &[len]), packet);

        Ok([len]
            .into_iter()
            .chain(packet.iter().copied())
            .chain(crc.to_le_bytes()))
    }

    fn frame_len(&self, received: &[u8]) -> Result<Option<usize>, FrameError> {
        Ok(received
            .first()
            .map(|&len| usize::from(len) + Self::OVERHEAD))
    }

    fn decode<'a>(&self, frame: &'a [u8]) -> Result<&'a [u8], FrameError> {
        let [len, payload @ .., _, _] = frame else {
            return Err(FrameError::Malformed);
        };

        if payload.len() != usize::from(*len) {
            return Err(FrameError::Malformed);
        }

        if crc16(CRC_INIT, frame) != 0 {
            return Err(FrameError::Checksum);
        }

        Ok(payload)
    }
}
