//! Field types of the commands.

/// Declares a field enum that covers every bit pattern of its field.
macro_rules! field_enum {
    (
        $(#[$meta:meta])*
        $name:ident { $($(#[$variant_meta:meta])* $variant:ident = $bits:literal,)+ }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
        #[cfg_attr(feature = "defmt", derive(defmt::Format))]
        #[repr(u8)]
        pub enum $name {
            $($(#[$variant_meta])* $variant = $bits,)+
        }

        impl $name {
            /// All variants, in the order of their bit patterns.
            const ALL: &'static [Self] = &[$(Self::$variant),+];

            /// Returns the bit pattern.
            #[must_use]
            #[expect(
                clippy::as_conversions,
                reason = "reads the discriminant of a fieldless `#[repr(u8)]` enum; `From` is not const"
            )]
            pub const fn into_bits(self) -> u8 {
                self as u8
            }

            /// Returns the variant for a bit pattern. Bits outside the field are ignored.
            #[must_use]
            #[expect(
                clippy::as_conversions,
                clippy::arithmetic_side_effects,
                clippy::indexing_slicing,
                reason = "`ALL` is not empty, so the remainder is a valid index; `u8` to `usize` is lossless"
            )]
            pub const fn from_bits(bits: u8) -> Self {
                // The variants cover the whole field, so their number is a power of two.
                Self::ALL[bits as usize % Self::ALL.len()]
            }
        }
    };
}

field_enum! {
    /// The frequency band (page 15).
    Band {
        /// Reserved. This is the power-on value; select a band before use.
        Reserved = 0b00,
        /// 433 MHz band: 430.24 MHz to 439.7575 MHz.
        Mhz433 = 0b01,
        /// 868 MHz band: 860.48 MHz to 879.515 MHz.
        Mhz868 = 0b10,
        /// 915 MHz band: 900.72 MHz to 929.2725 MHz.
        Mhz915 = 0b11,
    }
}

impl Band {
    /// The PLL frequency step in Hz, or `None` for the reserved band (page 17).
    #[must_use]
    pub const fn step_hz(self) -> Option<u32> {
        match self {
            Self::Reserved => None,
            Self::Mhz433 => Some(2_500),
            Self::Mhz868 => Some(5_000),
            Self::Mhz915 => Some(7_500),
        }
    }

    /// The frequency in Hz that `F = 0` stands for, `10 MHz * C1 * C2` (page 17).
    pub(crate) const fn base_hz(self) -> u32 {
        match self {
            Self::Reserved => 0,
            Self::Mhz433 => 430_000_000,
            Self::Mhz868 => 860_000_000,
            Self::Mhz915 => 900_000_000,
        }
    }
}

field_enum! {
    /// The response time of the valid data indicator, VDI (page 18).
    VdiResponse {
        /// VDI follows the data quality detector.
        Fast = 0b00,
        /// VDI needs the clock recovery lock and either RSSI or data quality.
        Medium = 0b01,
        /// VDI needs the clock recovery lock, RSSI and data quality.
        Slow = 0b10,
        /// VDI is always active.
        AlwaysOn = 0b11,
    }
}

field_enum! {
    /// The receiver baseband bandwidth (page 18).
    Bandwidth {
        /// Reserved.
        Reserved0 = 0b000,
        /// 400 kHz.
        Khz400 = 0b001,
        /// 340 kHz.
        Khz340 = 0b010,
        /// 270 kHz.
        Khz270 = 0b011,
        /// 200 kHz.
        Khz200 = 0b100,
        /// 134 kHz.
        Khz134 = 0b101,
        /// 67 kHz.
        Khz67 = 0b110,
        /// Reserved.
        Reserved7 = 0b111,
    }
}

field_enum! {
    /// The LNA gain relative to the maximum (page 19).
    LnaGain {
        /// 0 dB, the maximum.
        Db0 = 0b00,
        /// -6 dB.
        Minus6Db = 0b01,
        /// -14 dB.
        Minus14Db = 0b10,
        /// -20 dB.
        Minus20Db = 0b11,
    }
}

field_enum! {
    /// The RSSI detector threshold (page 19).
    ///
    /// The real threshold is this value plus the LNA gain.
    RssiThreshold {
        /// -103 dBm.
        Minus103Dbm = 0b000,
        /// -97 dBm.
        Minus97Dbm = 0b001,
        /// -91 dBm.
        Minus91Dbm = 0b010,
        /// -85 dBm.
        Minus85Dbm = 0b011,
        /// -79 dBm.
        Minus79Dbm = 0b100,
        /// -73 dBm.
        Minus73Dbm = 0b101,
        /// Reserved.
        Reserved6 = 0b110,
        /// Reserved.
        Reserved7 = 0b111,
    }
}

field_enum! {
    /// The automatic operation mode of the frequency control (page 21).
    AfcMode {
        /// The host controls the strobe bit.
        Off = 0b00,
        /// Runs once after each power-up.
        Once = 0b01,
        /// Keeps the offset only while VDI is high. Use it with several transmitters.
        KeepWhileReceiving = 0b10,
        /// Keeps the offset regardless of VDI. Use it with a single transmitter.
        Keep = 0b11,
    }
}

field_enum! {
    /// The limit of the frequency offset register, in PLL steps (page 22).
    AfcRange {
        /// No restriction.
        Unrestricted = 0b00,
        /// +15 to -16 steps.
        Steps16 = 0b01,
        /// +7 to -8 steps.
        Steps8 = 0b10,
        /// +3 to -4 steps.
        Steps4 = 0b11,
    }
}

field_enum! {
    /// The output power relative to the maximum (page 23).
    OutputPower {
        /// 0 dB, the maximum.
        Max = 0b000,
        /// -2.5 dB.
        Minus2_5Db = 0b001,
        /// -5 dB.
        Minus5Db = 0b010,
        /// -7.5 dB.
        Minus7_5Db = 0b011,
        /// -10 dB.
        Minus10Db = 0b100,
        /// -12.5 dB.
        Minus12_5Db = 0b101,
        /// -15 dB.
        Minus15Db = 0b110,
        /// -17.5 dB.
        Minus17_5Db = 0b111,
    }
}

field_enum! {
    /// The frequency of the clock output for the microcontroller (page 26).
    ClockOutput {
        /// 1 MHz.
        Mhz1 = 0b000,
        /// 1.25 MHz.
        Mhz1_25 = 0b001,
        /// 1.66 MHz.
        Mhz1_66 = 0b010,
        /// 2 MHz.
        Mhz2 = 0b011,
        /// 2.5 MHz.
        Mhz2_5 = 0b100,
        /// 3.33 MHz.
        Mhz3_33 = 0b101,
        /// 5 MHz.
        Mhz5 = 0b110,
        /// 10 MHz.
        Mhz10 = 0b111,
    }
}
