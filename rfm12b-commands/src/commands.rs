//! The commands and their parameter fields.
//!
//! Field names follow the datasheet. The fixed bits of each command are padding here and come
//! from [`Command::OPCODE`](crate::Command::OPCODE).

use crate::types::{
    AfcMode, AfcRange, Band, Bandwidth, ClockOutput, LnaGain, OutputPower, RssiThreshold,
    VdiResponse,
};
use bitfield_struct::bitfield;
use core::num::NonZeroU32;

/// Configuration Setting: frequency band, crystal load and data buffers (page 15).
#[bitfield(u16, order = Msb)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Configuration {
    #[bits(8)]
    __: u8,

    /// Enables the TX data register.
    #[bits(1)]
    pub el: bool,

    /// Enables the RX FIFO.
    #[bits(1)]
    pub ef: bool,

    /// The frequency band.
    #[bits(2, default = Band::Reserved)]
    pub band: Band,

    /// The crystal load capacitance: `8.5 pF + x * 0.5 pF`.
    #[bits(4, default = 8)]
    pub x: u8,
}

command!(Configuration, 0x8000, 0x00FF);

/// Power Management: turns the blocks of the chip on and off (page 15).
#[bitfield(u16, order = Msb)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct PowerManagement {
    #[bits(8)]
    __: u8,

    /// Enables the whole receiver chain. Wins over [`et`](Self::et).
    #[bits(1)]
    pub er: bool,

    /// Enables the receiver baseband.
    #[bits(1)]
    pub ebb: bool,

    /// Enables the PLL and the power amplifier, and starts the transmission.
    #[bits(1)]
    pub et: bool,

    /// Enables the synthesizer.
    #[bits(1)]
    pub es: bool,

    /// Enables the crystal oscillator.
    #[bits(1, default = true)]
    pub ex: bool,

    /// Enables the low battery detector.
    #[bits(1)]
    pub eb: bool,

    /// Enables the wake-up timer.
    #[bits(1)]
    pub ew: bool,

    /// Disables the clock output.
    #[bits(1)]
    pub dc: bool,
}

command!(PowerManagement, 0x8200, 0x00FF);

/// Frequency Setting: the carrier frequency within the band (page 17).
///
/// The chip ignores values outside [`Self::MIN`] to [`Self::MAX`].
#[bitfield(u16, order = Msb)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Frequency {
    #[bits(4)]
    __: u8,

    /// The frequency parameter `F`.
    #[bits(12, default = 0x680)]
    pub f: u16,
}

command!(Frequency, 0xA000, 0x0FFF);

/// Data Rate: the bit rate of transmitter and receiver (page 17).
#[bitfield(u16, order = Msb)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct DataRate {
    #[bits(8)]
    __: u8,

    /// Divides the bit rate by 8.
    #[bits(1)]
    pub cs: bool,

    /// The rate parameter `R`.
    #[bits(7, default = 0x23)]
    pub r: u8,
}

command!(DataRate, 0xC600, 0x00FF);

/// Receiver Control: bandwidth, gain, thresholds and the function of pin 16 (page 17).
#[bitfield(u16, order = Msb)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct ReceiverControl {
    #[bits(5)]
    __: u8,

    /// Makes pin 16 the VDI output. Otherwise it is the interrupt input.
    #[bits(1)]
    pub p16: bool,

    /// The VDI response time.
    #[bits(2, default = VdiResponse::Fast)]
    pub d: VdiResponse,

    /// The baseband bandwidth.
    #[bits(3, default = Bandwidth::Khz200)]
    pub i: Bandwidth,

    /// The LNA gain.
    #[bits(2, default = LnaGain::Db0)]
    pub g: LnaGain,

    /// The RSSI detector threshold.
    #[bits(3, default = RssiThreshold::Minus103Dbm)]
    pub r: RssiThreshold,
}

command!(ReceiverControl, 0x9000, 0x07FF);

/// Data Filter: clock recovery, filter type and data quality threshold (page 19).
#[bitfield(u16, order = Msb)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct DataFilter {
    #[bits(8)]
    __: u8,

    /// Lets the clock recovery switch from fast to slow mode by itself.
    #[bits(1)]
    pub al: bool,

    /// Selects the fast clock recovery mode. No effect if [`al`](Self::al) is set.
    #[bits(1)]
    pub ml: bool,

    #[bits(1)]
    __: u8,

    /// Selects the analog RC filter. The FIFO needs the digital filter.
    #[bits(1)]
    pub s: bool,

    #[bits(1)]
    __: u8,

    /// The data quality detector threshold.
    #[bits(3, default = 4)]
    pub f: u8,
}

command!(DataFilter, 0xC228, 0x00D7);

/// FIFO and Reset Mode (page 20).
#[bitfield(u16, order = Msb)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct FifoReset {
    #[bits(8)]
    __: u8,

    /// The number of received bits that triggers the FIFO interrupt.
    #[bits(4, default = 8)]
    pub f: u8,

    /// Uses a synchron pattern of one byte instead of two.
    #[bits(1)]
    pub sp: bool,

    /// Fills the FIFO always, without a synchron pattern.
    #[bits(1)]
    pub al: bool,

    /// Enables the FIFO fill after the synchron pattern.
    ///
    /// Clear and set this bit to restart the pattern recognition.
    #[bits(1)]
    pub ff: bool,

    /// Disables the highly sensitive reset mode.
    #[bits(1)]
    pub dr: bool,
}

command!(FifoReset, 0xCA00, 0x00FF);

/// Synchron Pattern: the programmable byte of the pattern (page 21).
#[bitfield(u16, order = Msb)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct SyncPattern {
    #[bits(8)]
    __: u8,

    /// The last byte of the synchron pattern.
    #[bits(8, default = 0xD4)]
    pub b: u8,
}

command!(SyncPattern, 0xCE00, 0x00FF);

/// AFC: automatic frequency control (page 21).
#[bitfield(u16, order = Msb)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Afc {
    #[bits(8)]
    __: u8,

    /// The automatic operation mode.
    #[bits(2, default = AfcMode::Keep)]
    pub a: AfcMode,

    /// The limit of the frequency offset.
    #[bits(2, default = AfcRange::Steps4)]
    pub rl: AfcRange,

    /// The strobe: a rising edge stores the latest frequency error.
    #[bits(1)]
    pub st: bool,

    /// Selects the high accuracy mode, which takes twice as long.
    #[bits(1, default = true)]
    pub fi: bool,

    /// Enables the frequency offset register.
    #[bits(1, default = true)]
    pub oe: bool,

    /// Enables the offset calculation.
    #[bits(1, default = true)]
    pub en: bool,
}

command!(Afc, 0xC400, 0x00FF);

/// TX Configuration Control: modulation and output power (page 23).
#[bitfield(u16, order = Msb)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct TxConfiguration {
    #[bits(7)]
    __: u8,

    /// Inverts the modulation polarity.
    #[bits(1)]
    pub mp: bool,

    /// The deviation parameter `M`: `(M + 1) * 15 kHz`.
    #[bits(4)]
    pub m: u8,

    #[bits(1)]
    __: u8,

    /// The output power.
    #[bits(3, default = OutputPower::Max)]
    pub p: OutputPower,
}

command!(TxConfiguration, 0x9800, 0x01F7);

/// PLL Setting (page 24).
///
/// The power-on values cover almost all applications.
///
/// Bit 4 is always 1. Older chips power on with 0 there (`CC67h`), and the oscillator of some of
/// them then fails. `HopeRF`'s RF12B programming guide says to write `CC77h`, the default here.
#[bitfield(u16, order = Msb)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Pll {
    #[bits(9)]
    __: u16,

    /// The drive strength of the clock output.
    #[bits(2, default = 3)]
    pub ob: u8,

    #[bits(1)]
    __: u8,

    /// Enables the delay in the phase detector.
    #[bits(1)]
    pub dly: bool,

    /// Disables the dithering in the PLL loop.
    #[bits(1, default = true)]
    pub ddit: bool,

    #[bits(1)]
    __: u8,

    /// Selects the PLL bandwidth for bit rates above 86.2 kbps.
    #[bits(1, default = true)]
    pub bw0: bool,
}

command!(Pll, 0xCC12, 0x006D);

/// Transmitter Register Write: the next byte to transmit (page 24).
#[bitfield(u16, order = Msb)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct TxWrite {
    #[bits(8)]
    __: u8,

    /// The data byte.
    #[bits(8, default = 0xAA)]
    pub t: u8,
}

command!(TxWrite, 0xB800, 0x00FF);

/// Wake-Up Timer: the period is `1.03 ms * M * 2^R + 0.5 ms` (page 25).
#[bitfield(u16, order = Msb)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct WakeUpTimer {
    #[bits(3)]
    __: u8,

    /// The exponent `R`, 0 to 29.
    #[bits(5, default = 1)]
    pub r: u8,

    /// The multiplier `M`.
    #[bits(8, default = 0x96)]
    pub m: u8,
}

command!(WakeUpTimer, 0xE000, 0x1FFF);

/// Low Duty-Cycle: periodic reception with the wake-up timer (page 25).
#[bitfield(u16, order = Msb)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct LowDutyCycle {
    #[bits(8)]
    __: u8,

    /// The duty-cycle parameter `D`: `(D * 2 + 1) / M`.
    #[bits(7, default = 7)]
    pub d: u8,

    /// Enables the low duty-cycle mode.
    #[bits(1)]
    pub en: bool,
}

command!(LowDutyCycle, 0xC800, 0x00FF);

/// Low Battery Detector and Microcontroller Clock Divider (page 26).
#[bitfield(u16, order = Msb)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct BatteryClock {
    #[bits(8)]
    __: u8,

    /// The clock output frequency.
    #[bits(3, default = ClockOutput::Mhz1)]
    pub d: ClockOutput,

    #[bits(1)]
    __: u8,

    /// The battery threshold: `2.25 V + v * 0.1 V`.
    #[bits(4)]
    pub v: u8,
}

command!(BatteryClock, 0xC000, 0x00EF);

/// Receiver FIFO Read: one received byte (page 21).
#[bitfield(u16, order = Msb)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct FifoRead {
    #[bits(8)]
    __: u8,

    /// The received byte.
    #[bits(8)]
    pub data: u8,
}

query!(FifoRead, 0xB000);

/// Status Read (page 27).
///
/// A read clears `por`, `wkup` and an RX FIFO overflow, and releases the interrupt of `lbd`.
/// A TX underrun stays until the transmitter and the TX register are off, and `ext` follows
/// the interrupt input (page 28).
#[bitfield(u16, order = Msb)]
#[derive(PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Status {
    /// `RGIT` / `FFIT`: the TX register is ready for a byte, or the FIFO holds enough bits.
    ///
    /// The second meaning applies while [`PowerManagement::er`] is set.
    #[bits(1)]
    pub ready: bool,

    /// `POR`: a power-on reset occurred. All registers hold their power-on values.
    #[bits(1)]
    pub por: bool,

    /// `RGUR` / `FFOV`: TX register underrun, or RX FIFO overflow.
    ///
    /// The second meaning applies while [`PowerManagement::er`] is set.
    #[bits(1)]
    pub overrun: bool,

    /// `WKUP`: the wake-up timer expired.
    #[bits(1)]
    pub wkup: bool,

    /// `EXT`: the interrupt input is low.
    #[bits(1)]
    pub ext: bool,

    /// `LBD`: the supply voltage is below the threshold.
    #[bits(1)]
    pub lbd: bool,

    /// `FFEM`: the FIFO is empty.
    #[bits(1)]
    pub ffem: bool,

    /// `ATS` / `RSSI`: the antenna tuning detected a signal, or the signal is above the threshold.
    ///
    /// The second meaning applies while [`PowerManagement::er`] is set.
    #[bits(1)]
    pub signal: bool,

    /// `DQD`: the data quality detector output.
    #[bits(1)]
    pub dqd: bool,

    /// `CRL`: the clock recovery is locked.
    #[bits(1)]
    pub crl: bool,

    /// `ATGL`: toggles in each AFC cycle.
    #[bits(1)]
    pub atgl: bool,

    /// `OFFS(6)`: the sign of the frequency offset.
    #[bits(1)]
    pub offs_sign: bool,

    /// `OFFS(3..0)`: the low bits of the frequency offset.
    #[bits(4)]
    pub offs: u8,
}

query!(Status, 0x0000);

impl Frequency {
    /// The lowest valid frequency parameter.
    pub const MIN: u16 = 96;

    /// The highest valid frequency parameter.
    pub const MAX: u16 = 3903;

    /// Selects the PLL step nearest to a carrier frequency.
    ///
    /// Returns `None` if the band cannot reach the frequency.
    #[must_use]
    pub fn from_hz(band: Band, hz: u32) -> Option<Self> {
        let step = band.step_hz()?;
        let offset = hz.checked_sub(band.base_hz())?;
        let f = u16::try_from(offset.checked_add(step / 2)?.checked_div(step)?).ok()?;

        (Self::MIN..=Self::MAX)
            .contains(&f)
            .then(|| Self::new().with_f(f))
    }

    /// The carrier frequency in Hz, or `None` for the reserved band.
    #[must_use]
    pub fn hz(&self, band: Band) -> Option<u32> {
        // At most 900 MHz + 4095 * 7.5 kHz, which fits into 32 bits.
        u32::from(self.f())
            .checked_mul(band.step_hz()?)?
            .checked_add(band.base_hz())
    }
}

impl DataRate {
    /// The bit rate before division in units of 1/29 bit/s: 10 MHz.
    const REFERENCE: u32 = 10_000_000;

    /// Selects the setting nearest to a bit rate.
    ///
    /// Returns `None` outside of about 337 bit/s to 172 kbit/s. The digital receiver
    /// supports up to 115.2 kbit/s.
    #[must_use]
    pub fn from_bps(bps: u32) -> Option<Self> {
        [(false, 1), (true, 8)]
            .into_iter()
            .find_map(|(cs, prescaler)| {
                let divider = bps.checked_mul(29)?.checked_mul(prescaler)?;
                let steps = Self::REFERENCE
                    .checked_add(divider / 2)?
                    .checked_div(divider)?;
                let r = u8::try_from(steps.checked_sub(1)?).ok()?;

                // R = 0 is 345 kbit/s, which the TX register cannot sustain.
                (1..=127)
                    .contains(&r)
                    .then(|| Self::new().with_cs(cs).with_r(r))
            })
    }

    /// The bit rate in bit/s, rounded down.
    #[must_use]
    pub fn bps(&self) -> u32 {
        let prescaler = if self.cs() { 8 } else { 1 };
        // At most 29 * 8 * 128, so the multiplications never saturate.
        let divider = u32::from(self.r())
            .saturating_add(1)
            .saturating_mul(29)
            .saturating_mul(prescaler);

        Self::REFERENCE / NonZeroU32::new(divider).unwrap_or(NonZeroU32::MIN)
    }
}

impl TxConfiguration {
    /// Selects the frequency deviation nearest to `khz`.
    ///
    /// Returns `None` outside of 15 kHz to 240 kHz.
    #[must_use]
    pub fn with_deviation_khz(self, khz: u8) -> Option<Self> {
        if !(15..=240).contains(&khz) {
            return None;
        }

        // 1 to 16 steps of 15 kHz.
        let steps = khz.saturating_add(7) / 15;
        Some(self.with_m(steps.checked_sub(1)?))
    }
}
