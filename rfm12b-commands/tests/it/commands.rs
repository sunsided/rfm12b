//! Checks the command words against the datasheet and against JeeLib's settings.

use rfm12b_commands::*;

#[test]
fn defaults_are_the_power_on_values() {
    // Datasheet page 14, "Control Register Default Values".
    let words = [
        (Configuration::default().word(), 0x8008),
        (PowerManagement::default().word(), 0x8208),
        (Frequency::default().word(), 0xA680),
        (DataRate::default().word(), 0xC623),
        (ReceiverControl::default().word(), 0x9080),
        (DataFilter::default().word(), 0xC22C),
        (FifoReset::default().word(), 0xCA80),
        (SyncPattern::default().word(), 0xCED4),
        (FifoRead::OPCODE, 0xB000),
        (Afc::default().word(), 0xC4F7),
        (TxConfiguration::default().word(), 0x9800),
        (Pll::default().word(), 0xCC77),
        (TxWrite::default().word(), 0xB8AA),
        (WakeUpTimer::default().word(), 0xE196),
        (LowDutyCycle::default().word(), 0xC80E),
        (BatteryClock::default().word(), 0xC000),
        (Status::OPCODE, 0x0000),
    ];

    for (index, (word, expected)) in words.into_iter().enumerate() {
        assert_eq!(word, expected, "command {index}");
    }
}

#[test]
fn queries_decode_the_response_word() {
    assert_eq!(Status::decode(&0x8000), Ok(Status::new().with_ready(true)));
    assert_eq!(FifoRead::decode(&0x00A5).map(|read| read.data()), Ok(0xA5));
}

#[test]
fn status_bits_follow_the_read_sequence() {
    // Datasheet page 27.
    assert!(Status::from(0x8000).ready());
    assert!(Status::from(0x4000).por());
    assert!(Status::from(0x2000).overrun());
    assert!(Status::from(0x0200).ffem());
    assert!(Status::from(0x0100).signal());
    assert_eq!(Status::from(0x000F).offs(), 15);
}

#[test]
fn frequency_conversion() {
    for (band, hz, f) in [
        (Band::Mhz433, 433_920_000, 1568),
        (Band::Mhz868, 868_000_000, 1600),
        (Band::Mhz915, 912_000_000, 1600),
        (Band::Mhz433, 430_240_000, 96),
        (Band::Mhz915, 929_272_500, 3903),
    ] {
        let frequency = Frequency::from_hz(band, hz).unwrap();
        assert_eq!((frequency.f(), frequency.hz(band)), (f, Some(hz)));
    }

    assert_eq!(Frequency::from_hz(Band::Mhz433, 430_000_000), None);
    assert_eq!(Frequency::from_hz(Band::Mhz433, 868_000_000), None);
    assert_eq!(Frequency::from_hz(Band::Mhz433, u32::MAX), None);
    assert_eq!(Frequency::from_hz(Band::Reserved, 434_000_000), None);
}

#[test]
fn data_rate_conversion() {
    assert_eq!(DataRate::from_bps(9_600).unwrap().word(), 0xC623);
    assert_eq!(DataRate::from_bps(115_200).unwrap().r(), 2);
    assert_eq!(DataRate::from_bps(49_200).unwrap().bps(), 49_261);

    let slow = DataRate::from_bps(600).unwrap();
    assert!(slow.cs());
    assert!((595..=605).contains(&slow.bps()));

    for invalid in [0, 100, 400_000, u32::MAX] {
        assert_eq!(DataRate::from_bps(invalid), None);
    }
}

#[test]
fn deviation_conversion() {
    let m = |khz| {
        TxConfiguration::new()
            .with_deviation_khz(khz)
            .map(|r| r.m())
    };
    assert_eq!([m(15), m(90), m(240)], [Some(0), Some(5), Some(15)]);
    assert_eq!([m(14), m(241)], [None, None]);
}

/// Checks that a raw word cannot change the fixed bits of a command, and that exactly the field
/// bits (those that show in `Debug`, which skips padding) reach the word.
fn assert_padding_is_dropped<C: CommandWord + From<u16> + core::fmt::Debug>(name: &str) {
    let empty = format!("{:?}", C::from(0_u16));
    for bit in 0_u32..16 {
        let raw = 1_u16 << bit;
        let command = C::from(raw);
        let is_field = format!("{command:?}") != empty;
        let expected = if is_field { C::OPCODE | raw } else { C::OPCODE };
        assert_eq!(command.word(), expected, "{name} bit {bit}");
    }
}

#[test]
fn raw_padding_bits_do_not_reach_the_word() {
    assert_eq!(Frequency::from(0x4000).word(), 0xA000, "padding bit 14");
    assert_eq!(Frequency::from(0xFFFF).word(), 0xAFFF, "all bits set");

    assert_padding_is_dropped::<Configuration>("Configuration");
    assert_padding_is_dropped::<PowerManagement>("PowerManagement");
    assert_padding_is_dropped::<Frequency>("Frequency");
    assert_padding_is_dropped::<DataRate>("DataRate");
    assert_padding_is_dropped::<ReceiverControl>("ReceiverControl");
    assert_padding_is_dropped::<DataFilter>("DataFilter");
    assert_padding_is_dropped::<FifoReset>("FifoReset");
    assert_padding_is_dropped::<SyncPattern>("SyncPattern");
    assert_padding_is_dropped::<Afc>("Afc");
    assert_padding_is_dropped::<TxConfiguration>("TxConfiguration");
    assert_padding_is_dropped::<Pll>("Pll");
    assert_padding_is_dropped::<TxWrite>("TxWrite");
    assert_padding_is_dropped::<WakeUpTimer>("WakeUpTimer");
    assert_padding_is_dropped::<LowDutyCycle>("LowDutyCycle");
    assert_padding_is_dropped::<BatteryClock>("BatteryClock");
}
