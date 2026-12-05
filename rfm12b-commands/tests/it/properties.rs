//! Property tests of the command encoding: queries decode every word losslessly, and the unit
//! conversions produce words of their own command, with parameters in the documented ranges.

use proptest::prelude::*;
use rfm12b_commands::*;

/// Returns any band that has a PLL step.
fn band() -> impl Strategy<Value = Band> {
    prop_oneof![Just(Band::Mhz433), Just(Band::Mhz868), Just(Band::Mhz915)]
}

proptest! {
    /// Every status word decodes and encodes back to itself.
    #[test]
    fn status_decodes_losslessly(word in any::<u16>()) {
        let Ok(status) = Status::decode(&word);
        prop_assert_eq!(u16::from(status), word);
    }

    /// A FIFO read returns the low byte of the word.
    #[test]
    fn fifo_read_returns_the_low_byte(word in any::<u16>()) {
        let Ok(read) = FifoRead::decode(&word);
        prop_assert_eq!(read.data(), word.to_be_bytes()[1]);
    }

    /// A frequency that the band reaches maps to the nearest PLL step.
    #[test]
    fn frequency_is_the_nearest_step(band in band(), hz in any::<u32>()) {
        let step = band.step_hz().unwrap();

        if let Some(frequency) = Frequency::from_hz(band, hz) {
            prop_assert!((Frequency::MIN..=Frequency::MAX).contains(&frequency.f()));
            prop_assert_eq!(frequency.word() & 0xF000, Frequency::OPCODE);
            prop_assert!(frequency.hz(band).unwrap().abs_diff(hz) <= step / 2);
        }
    }

    /// A valid bit rate selects a rate parameter in 1 to 127.
    #[test]
    fn data_rate_stays_in_range(bps in any::<u32>()) {
        if let Some(rate) = DataRate::from_bps(bps) {
            prop_assert!((1..=127).contains(&rate.r()));
            prop_assert_eq!(rate.word() & 0xFF00, DataRate::OPCODE);
            prop_assert!(rate.bps() > 0);
        }
    }

    /// A deviation exists exactly for 15 kHz to 240 kHz, and the parameter fits 4 bits.
    #[test]
    fn deviation_stays_in_range(khz in any::<u8>()) {
        let config = TxConfiguration::new().with_deviation_khz(khz);
        prop_assert_eq!(config.is_some(), (15..=240).contains(&khz));
        prop_assert!(config.is_none_or(|config| config.m() <= 15));
    }
}
