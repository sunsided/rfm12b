//! The packet format of JeeLib's RF12 driver.

use super::{CRC_INIT, FrameError, Framing, crc16};
use bitfield_struct::bitfield;

/// The packet format of JeeLib's RF12 driver (version 2), as used by JeeNode boards.
///
/// A frame holds a [`Header`], a length byte, up to 66 bytes of payload and a CRC-16. The CRC
/// also covers the group, which is the last synchron byte. Set the same value with
/// [`Config::with_sync_byte`](crate::Config::with_sync_byte).
///
/// Group 0 and the encryption of JeeLib are not supported. The format does not filter by node;
/// check the [`Header`] of received packets.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct JeeLib {
    /// The group, 1 to 255.
    group: u8,
}

impl JeeLib {
    /// The longest payload.
    pub const MAX_PAYLOAD: usize = 66;

    /// The number of bytes that the format adds to the payload.
    pub const OVERHEAD: usize = 4;

    /// The size of a receive buffer that holds every valid frame.
    pub const MAX_FRAME: usize = Self::MAX_PAYLOAD + Self::OVERHEAD;

    /// Creates the format for a group. The default group of JeeLib is 212 (`D4h`).
    #[must_use]
    pub const fn new(group: u8) -> Self {
        Self { group }
    }
}

/// The header byte of a JeeLib packet.
#[bitfield(u8, order = Msb)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Header {
    /// `CTL`: marks an acknowledgement, if [`ack`](Self::ack) is not set.
    pub ctl: bool,

    /// `DST`: [`node`](Self::node) is the destination. Otherwise it is the source, and the
    /// packet is a broadcast.
    pub dst: bool,

    /// `ACK`: the sender wants an acknowledgement.
    pub ack: bool,

    /// The node, 1 to 31.
    #[bits(5)]
    pub node: u8,
}

/// A JeeLib packet.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct JeePacket<'a> {
    /// Address and flags.
    pub header: Header,
    /// The payload, at most [`JeeLib::MAX_PAYLOAD`] bytes.
    pub payload: &'a [u8],
}

impl Framing for JeeLib {
    type Packet<'a> = JeePacket<'a>;

    fn encode<'a>(
        &'a self,
        packet: JeePacket<'a>,
    ) -> Result<impl Iterator<Item = u8> + 'a, FrameError> {
        let len = u8::try_from(packet.payload.len()).map_err(|_| FrameError::PayloadTooLong)?;

        if packet.payload.len() > Self::MAX_PAYLOAD {
            return Err(FrameError::PayloadTooLong);
        }

        let header = u8::from(packet.header);
        let crc = crc16(CRC_INIT, &[self.group, header, len]);
        let crc = crc16(crc, packet.payload);

        Ok([header, len]
            .into_iter()
            .chain(packet.payload.iter().copied())
            .chain(crc.to_le_bytes()))
    }

    fn frame_len(&self, received: &[u8]) -> Result<Option<usize>, FrameError> {
        match received.get(1).copied().map(usize::from) {
            Some(len) if len > Self::MAX_PAYLOAD => Err(FrameError::PayloadTooLong),
            len => Ok(len.map(|len| len.saturating_add(Self::OVERHEAD))),
        }
    }

    fn decode<'a>(&self, frame: &'a [u8]) -> Result<JeePacket<'a>, FrameError> {
        let [header, len, payload @ .., _, _] = frame else {
            return Err(FrameError::Malformed);
        };

        if payload.len() != usize::from(*len) {
            return Err(FrameError::Malformed);
        }

        if crc16(crc16(CRC_INIT, &[self.group]), frame) != 0 {
            return Err(FrameError::Checksum);
        }

        Ok(JeePacket {
            header: Header::from(*header),
            payload,
        })
    }
}
