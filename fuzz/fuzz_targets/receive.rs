//! Fuzzes the receive path with arbitrary bytes on the air.
//!
//! The first input byte selects the packet format, the rest arrives after the preamble and the
//! synchron pattern. Noise, a damaged frame or a hostile sender can send anything. The driver
//! must never panic, must return to idle, and every packet that it accepts must encode back
//! into the bytes that it received.

#![no_main]

use core::cell::RefCell;
use libfuzzer_sys::fuzz_target;
use rfm12b::{Band, Config, Framing, JeeLib, LengthCrc, Rfm12b};
use rfm12b_sim::{FakeDelay, FakeIrq, FakeSpi, Rfm12bModel};

/// The preamble and the default synchron pattern `2DD4h`.
const PREFIX: [u8; 4] = [0xAA, 0xAA, 0x2D, 0xD4];

/// The longest frame of both formats: `LengthCrc` with 255 bytes of payload.
const MAX_FRAME: usize = 255 + LengthCrc::OVERHEAD;

/// The wait for the first byte, in milliseconds.
const TIMEOUT_MS: u32 = 100;

fuzz_target!(|input: &[u8]| {
    let Some((&format, air)) = input.split_first() else {
        return;
    };

    let model = RefCell::new(Rfm12bModel::new());
    let mut radio = Rfm12b::new(
        FakeSpi::new(&model),
        FakeIrq::new(&model),
        FakeDelay::new(&model),
        Config::new(Band::Mhz433),
    );
    radio.init().expect("the model starts");

    let transmission: Vec<u8> = PREFIX.iter().chain(air).copied().collect();
    model.borrow_mut().inject(&transmission);

    let mut buffer = [0; MAX_FRAME];

    if format & 1 == 0 {
        if let Ok(payload) = radio.receive_frame(&LengthCrc, &mut buffer, Some(TIMEOUT_MS)) {
            assert_round_trip(&LengthCrc, payload, air);
        }
    } else {
        let group = JeeLib::new(0xD4);
        if let Ok(packet) = radio.receive_frame(&group, &mut buffer, Some(TIMEOUT_MS)) {
            assert_round_trip(&group, packet, air);
        }
    }

    let model = model.borrow();
    assert!(
        !model.is_transmitting() && !model.is_receiving(),
        "the radio returns to idle"
    );
});

/// Checks that a received packet encodes into the first bytes on the air.
fn assert_round_trip<'a, F: Framing>(framing: &'a F, packet: F::Packet<'a>, air: &[u8]) {
    let frame: Vec<u8> = framing
        .encode(packet)
        .expect("a received packet encodes")
        .collect();
    assert!(
        air.starts_with(&frame),
        "the packet encodes into the received frame"
    );
}
