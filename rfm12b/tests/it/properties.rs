//! Property tests of the packet formats and of a transmission through the behavioral model.

use core::cell::RefCell;
use proptest::prelude::*;
use rfm12b::{Band, Config, FrameError, Framing, Header, JeeLib, JeePacket, LengthCrc, Rfm12b};
use rfm12b_sim::{FakeDelay, FakeIrq, FakeSpi, Rfm12bModel};

/// Encodes a packet into a vector.
fn encode<'a, F: Framing>(framing: &'a F, packet: F::Packet<'a>) -> Result<Vec<u8>, FrameError> {
    framing.encode(packet).map(Iterator::collect)
}

/// Feeds a frame byte by byte to [`Framing::frame_len`] and returns the first known length.
fn frame_len<F: Framing>(framing: &F, frame: &[u8]) -> Result<Option<usize>, FrameError> {
    for received in (0..=frame.len()).filter_map(|len| frame.get(..len)) {
        if let Some(len) = framing.frame_len(received)? {
            return Ok(Some(len));
        }
    }

    Ok(None)
}

proptest! {
    /// A `LengthCrc` frame announces its length and decodes into the payload.
    #[test]
    fn length_crc_round_trip(payload in prop::collection::vec(any::<u8>(), 0..=255)) {
        let frame = encode(&LengthCrc, payload.as_slice())?;

        prop_assert_eq!(frame.len().checked_sub(payload.len()), Some(LengthCrc::OVERHEAD));
        prop_assert_eq!(frame_len(&LengthCrc, &frame)?, Some(frame.len()));
        prop_assert_eq!(LengthCrc.decode(&frame), Ok(payload.as_slice()));
    }

    /// The CRC of `LengthCrc` detects every single bit error.
    #[test]
    fn length_crc_detects_bit_errors(
        payload in prop::collection::vec(any::<u8>(), 1..=64),
        bit in any::<prop::sample::Index>(),
    ) {
        let mut frame = encode(&LengthCrc, payload.as_slice())?;
        let bit = bit.index(frame.len().saturating_mul(8));
        frame[bit / 8] ^= 1 << (bit % 8);

        prop_assert_ne!(LengthCrc.decode(&frame), Ok(payload.as_slice()));
    }

    /// A `JeeLib` frame announces its length and decodes into the packet.
    #[test]
    fn jeelib_round_trip(
        group in 1..=u8::MAX,
        header in any::<u8>(),
        payload in prop::collection::vec(any::<u8>(), 0..=JeeLib::MAX_PAYLOAD),
    ) {
        let format = JeeLib::new(group);
        let packet = JeePacket { header: Header::from(header), payload: &payload };
        let frame = encode(&format, packet)?;

        prop_assert_eq!(frame.len().checked_sub(payload.len()), Some(JeeLib::OVERHEAD));
        prop_assert_eq!(frame_len(&format, &frame)?, Some(frame.len()));
        prop_assert_eq!(format.decode(&frame), Ok(packet));
    }

    /// A packet that the driver sends comes back unchanged through the model.
    #[test]
    fn transmission_round_trip(payload in prop::collection::vec(any::<u8>(), 0..=32)) {
        let model = RefCell::new(Rfm12bModel::new());
        let mut radio = Rfm12b::new(
            FakeSpi::new(&model),
            FakeIrq::new(&model),
            FakeDelay::new(&model),
            Config::new(Band::Mhz433),
        );
        radio.init().unwrap();
        radio.transmit_frame(&LengthCrc, payload.as_slice()).unwrap();

        let sent = model.borrow().transmitted().to_vec();
        model.borrow_mut().inject(&sent);

        let mut buffer = [0; 32 + LengthCrc::OVERHEAD];
        let received = radio.receive_frame(&LengthCrc, &mut buffer, Some(100)).unwrap();
        prop_assert_eq!(received, payload.as_slice());
    }
}
