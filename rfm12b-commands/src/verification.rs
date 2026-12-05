//! Kani proof harnesses. Built only under `cargo kani`.
//!
//! The harnesses take free inputs (`kani::any()`), so each proof covers every value of its
//! arguments: every frequency and band, every bit rate, every deviation and every bit pattern
//! of a field enum. None of the conversions loops over its input, so no unwinding bound is
//! needed.

use crate::{
    AfcMode, AfcRange, Band, Bandwidth, ClockOutput, Command, CommandWord, DataRate, Frequency,
    LnaGain, OutputPower, RssiThreshold, TxConfiguration, VdiResponse,
};

/// `Frequency::from_hz` never panics, keeps `F` in its valid range and selects a frequency
/// that `hz` converts back without overflow.
#[kani::proof]
fn frequency_from_hz_is_valid() {
    let band = Band::from_bits(kani::any());
    let hz: u32 = kani::any();

    if let Some(frequency) = Frequency::from_hz(band, hz) {
        assert!(
            (Frequency::MIN..=Frequency::MAX).contains(&frequency.f()),
            "F is in range"
        );
        assert!(frequency.hz(band).is_some(), "the frequency converts back");
        assert_eq!(
            frequency.word() & 0xF000,
            Frequency::OPCODE,
            "the word is a frequency command"
        );
    }
}

/// `Frequency::hz` never overflows for any `F` in a band with a PLL step.
#[kani::proof]
fn frequency_hz_never_overflows() {
    let band = Band::from_bits(kani::any());
    let frequency = Frequency::new().with_f(kani::any::<u16>() & 0x0FFF);

    assert_eq!(
        frequency.hz(band).is_some(),
        band.step_hz().is_some(),
        "only the reserved band has no frequency"
    );
}

/// `DataRate::from_bps` never panics and keeps `R` in 1 to 127.
#[kani::proof]
fn data_rate_from_bps_is_valid() {
    if let Some(rate) = DataRate::from_bps(kani::any()) {
        assert!((1..=127).contains(&rate.r()), "R is in range");
        assert!(rate.bps() > 0, "the bit rate is positive");
    }
}

/// `DataRate::bps` never panics for any setting.
#[kani::proof]
fn data_rate_bps_never_panics() {
    let rate = DataRate::new()
        .with_cs(kani::any())
        .with_r(kani::any::<u8>() & 0x7F);

    assert!(
        rate.bps() <= 10_000_000 / 29,
        "the bit rate is at most the reference"
    );
}

/// `TxConfiguration::with_deviation_khz` accepts exactly 15 kHz to 240 kHz.
#[kani::proof]
fn deviation_is_valid() {
    let khz: u8 = kani::any();
    let config = TxConfiguration::new().with_deviation_khz(khz);

    assert_eq!(
        config.is_some(),
        (15..=240).contains(&khz),
        "the valid range"
    );
}

/// Every field enum decodes every bit pattern and encodes it back within its field.
#[kani::proof]
fn field_enums_round_trip() {
    let bits: u8 = kani::any();

    assert_eq!(Band::from_bits(bits).into_bits(), bits & 0b11, "Band");
    assert_eq!(
        VdiResponse::from_bits(bits).into_bits(),
        bits & 0b11,
        "VdiResponse"
    );
    assert_eq!(
        Bandwidth::from_bits(bits).into_bits(),
        bits & 0b111,
        "Bandwidth"
    );
    assert_eq!(LnaGain::from_bits(bits).into_bits(), bits & 0b11, "LnaGain");
    assert_eq!(
        RssiThreshold::from_bits(bits).into_bits(),
        bits & 0b111,
        "RssiThreshold"
    );
    assert_eq!(AfcMode::from_bits(bits).into_bits(), bits & 0b11, "AfcMode");
    assert_eq!(
        AfcRange::from_bits(bits).into_bits(),
        bits & 0b11,
        "AfcRange"
    );
    assert_eq!(
        OutputPower::from_bits(bits).into_bits(),
        bits & 0b111,
        "OutputPower"
    );
    assert_eq!(
        ClockOutput::from_bits(bits).into_bits(),
        bits & 0b111,
        "ClockOutput"
    );
}
