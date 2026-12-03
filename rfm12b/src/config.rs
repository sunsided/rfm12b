//! The radio settings.

use rfm12b_registers::{
    Afc, AfcMode, AfcRange, Band, Bandwidth, Configuration, DataFilter, DataRate, Frequency,
    OutputPower, ReceiverControl, RssiThreshold, SyncPattern, TxConfiguration,
};

/// The radio settings.
///
/// Both ends of a link need the same band, frequency, bit rate and synchron byte. The defaults
/// are those of JeeLib: 49.2 kbit/s, 90 kHz deviation, 134 kHz bandwidth, synchron pattern
/// `2Dh D4h`.
///
/// The methods cover the usual settings. For everything else, change the registers directly.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Config {
    /// Band and crystal load capacitance. The driver controls `el` and `ef`.
    pub configuration: Configuration,
    /// The carrier frequency.
    pub frequency: Frequency,
    /// The bit rate.
    pub data_rate: DataRate,
    /// Bandwidth, LNA gain and thresholds.
    pub receiver: ReceiverControl,
    /// Clock recovery and data quality.
    pub data_filter: DataFilter,
    /// The last byte of the synchron pattern.
    pub sync: SyncPattern,
    /// Automatic frequency control.
    pub afc: Afc,
    /// Deviation and output power.
    pub tx: TxConfiguration,
}

impl Config {
    /// Creates the default settings for a band: 434 MHz, 868 MHz or 912 MHz.
    #[must_use]
    pub const fn new(band: Band) -> Self {
        Self {
            // 12 pF crystal load.
            configuration: Configuration::new().with_band(band).with_x(7),
            frequency: Frequency::new().with_f(1600),
            data_rate: DataRate::new().with_r(6),
            receiver: ReceiverControl::new()
                // As an input, pin 16 could trigger interrupts.
                .with_p16(true)
                .with_i(Bandwidth::Khz134)
                .with_r(RssiThreshold::Minus91Dbm),
            data_filter: DataFilter::new().with_al(true),
            sync: SyncPattern::new(),
            afc: Afc::new()
                .with_a(AfcMode::KeepWhileReceiving)
                .with_rl(AfcRange::Unrestricted)
                .with_fi(false),
            tx: TxConfiguration::new().with_m(5),
        }
    }

    /// Sets the carrier frequency. Returns `None` if the band cannot reach it.
    #[must_use]
    pub fn with_frequency_hz(mut self, hz: u32) -> Option<Self> {
        self.frequency = Frequency::from_hz(self.configuration.band(), hz)?;
        Some(self)
    }

    /// Sets the bit rate. Returns `None` if the radio does not support it.
    ///
    /// Higher bit rates need more deviation and bandwidth (datasheet page 37).
    #[must_use]
    pub fn with_bit_rate(mut self, bps: u32) -> Option<Self> {
        self.data_rate = DataRate::from_bps(bps)?;
        Some(self)
    }

    /// Sets the frequency deviation. Returns `None` outside of 15 kHz to 240 kHz.
    #[must_use]
    pub fn with_deviation_khz(mut self, khz: u8) -> Option<Self> {
        self.tx = self.tx.with_deviation_khz(khz)?;
        Some(self)
    }

    /// Sets the receiver bandwidth.
    #[must_use]
    pub const fn with_bandwidth(mut self, bandwidth: Bandwidth) -> Self {
        self.receiver = self.receiver.with_i(bandwidth);
        self
    }

    /// Sets the output power.
    #[must_use]
    pub const fn with_output_power(mut self, power: OutputPower) -> Self {
        self.tx = self.tx.with_p(power);
        self
    }

    /// Sets the last byte of the synchron pattern. JeeLib calls it the group.
    #[must_use]
    pub const fn with_sync_byte(mut self, byte: u8) -> Self {
        self.sync = SyncPattern::new().with_b(byte);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rfm12b_registers::WritableRegister;

    /// The words that `rf12_initialize` of JeeLib sends.
    #[test]
    fn defaults_match_jeelib() {
        let config = Config::new(Band::Mhz868);
        let configuration = config.configuration.with_el(true).with_ef(true);
        assert_eq!(configuration.command(), 0x80E7);
        assert_eq!(config.frequency.command(), 0xA640);
        assert_eq!(config.data_rate.command(), 0xC606);
        assert_eq!(config.receiver.command(), 0x94A2);
        assert_eq!(config.data_filter.command(), 0xC2AC);
        assert_eq!(config.afc.command(), 0xC483);
        assert_eq!(config.tx.command(), 0x9850);
    }
}
