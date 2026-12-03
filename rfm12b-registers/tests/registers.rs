//! Checks the command words against the datasheet and against JeeLib's settings.

use rfm12b_registers::*;

#[test]
fn defaults_are_the_power_on_values() {
    // Datasheet page 14, "Control Register Default Values".
    assert_eq!(Configuration::default().command(), 0x8008);
    assert_eq!(PowerManagement::default().command(), 0x8208);
    assert_eq!(Frequency::default().command(), 0xA680);
    assert_eq!(DataRate::default().command(), 0xC623);
    assert_eq!(ReceiverControl::default().command(), 0x9080);
    assert_eq!(DataFilter::default().command(), 0xC22C);
    assert_eq!(FifoReset::default().command(), 0xCA80);
    assert_eq!(SyncPattern::default().command(), 0xCED4);
    assert_eq!(FifoRead::COMMAND, 0xB000);
    assert_eq!(Afc::default().command(), 0xC4F7);
    assert_eq!(TxConfiguration::default().command(), 0x9800);
    assert_eq!(Pll::default().command(), 0xCC77);
    assert_eq!(TxWrite::default().command(), 0xB8AA);
    assert_eq!(WakeUpTimer::default().command(), 0xE196);
    assert_eq!(LowDutyCycle::default().command(), 0xC80E);
    assert_eq!(BatteryClock::default().command(), 0xC000);
    assert_eq!(Status::COMMAND, 0x0000);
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
    assert_eq!(DataRate::from_bps(9_600).unwrap().command(), 0xC623);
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
