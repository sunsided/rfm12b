//! # HopeRF RFM12B behavioral model
//!
//! A command-level model of the RFM12B transceiver, used in two places:
//!
//! - behind a fake SPI device ([`FakeSpi`]), interrupt pin ([`FakeIrq`]) and delay
//!   ([`FakeDelay`]) in host tests of the `rfm12b` driver, and
//! - in a [Wokwi](https://wokwi.com) custom chip (`sim/wokwi-chip`).
//!
//! The model implements the commands and their power-on values, the two TX registers, the
//! 16-bit RX FIFO with synchron pattern recognition, byte timing at the configured bit rate,
//! the status bits with their clear rules, and `nIRQ`.
//!
//! The air interface consists of bytes: [`Rfm12bModel::transmitted`] returns what the model
//! sent. [`Rfm12bModel::inject`] sends bytes to its receiver at the configured bit rate, and
//! [`Rfm12bModel::receive`] sends a single byte at once.
//!
//! ## Not modelled
//!
//! Startup times, the wake-up timer, low duty-cycle mode, the low battery detector, AFC,
//! signal strength, carrier frequency and modulation. Received bytes are always aligned.
//!
//! ## Assumptions
//!
//! An SPI word takes effect with its last bit. The chip shifts out the status word during all
//! commands except the FIFO read. An overflow drops the new byte. After an
//! underrun the transmitter sends `AAh` until it is turned off.

#![no_std]
#![forbid(unsafe_code)]

mod bus;

pub use bus::{FakeDelay, FakeIrq, FakeSpi};

use rfm12b_commands::{
    Command, Configuration, DataRate, FifoRead, FifoReset, PowerManagement, SOFTWARE_RESET,
    SYNC_BYTE_1, Status, SyncPattern, TxWrite,
};

/// The longest transmission or injected byte sequence that the model stores.
pub const AIR_CAPACITY: usize = 512;

/// The duration of one byte per step of the rate parameter `R + 1`: 8 bits of 29 periods of
/// the 10 MHz clock, in nanoseconds.
const BYTE_NS_PER_STEP: u64 = 8 * 29 * 100;

/// The capacity of the RX FIFO in bytes.
const FIFO_CAPACITY: usize = 2;

/// A byte sequence on the air.
#[derive(Debug, Clone)]
struct Air {
    /// The stored bytes; only the first `len` are valid.
    bytes: [u8; AIR_CAPACITY],
    /// The number of stored bytes.
    len: usize,
}

impl Air {
    /// Creates an empty sequence.
    const fn new() -> Self {
        Self {
            bytes: [0; AIR_CAPACITY],
            len: 0,
        }
    }

    /// Appends a byte. Drops it if the storage is full.
    fn push(&mut self, byte: u8) {
        if let Some(slot) = self.bytes.get_mut(self.len) {
            *slot = byte;
            self.len = self.len.saturating_add(1);
        }
    }

    /// The stored bytes.
    fn as_slice(&self) -> &[u8] {
        self.bytes.get(..self.len).unwrap_or_default()
    }
}

/// A behavioral model of the RFM12B.
#[derive(Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the flags are independent status bits of the chip"
)]
pub struct Rfm12bModel {
    /// Data buffer enable bits.
    configuration: Configuration,
    /// Receiver and transmitter enable bits.
    power: PowerManagement,
    /// The bit rate.
    rate: DataRate,
    /// FIFO control.
    fifo_mode: FifoReset,
    /// The last synchron byte.
    sync: SyncPattern,

    /// Bytes of the current SPI transaction.
    spi_index: usize,
    /// The first byte of the current SPI word.
    spi_high: u8,
    /// The word that the model shifts out.
    spi_response: u16,

    /// Latched power-on reset event.
    por: bool,
    /// Latched underrun or overflow event.
    overrun: bool,
    /// The TX register accepts a byte.
    tx_ready: bool,
    /// The byte on the air.
    tx_current: u8,
    /// The byte that follows.
    tx_next: Option<u8>,
    /// The last or current transmission.
    sent: Air,

    /// The received bytes the host did not read yet.
    fifo: [u8; FIFO_CAPACITY],
    /// The number of bytes in `fifo`.
    fifo_len: usize,
    /// The byte received before the current one, for the pattern recognition.
    previous: u8,
    /// The synchron pattern was found.
    synchronized: bool,
    /// Bytes on their way to the receiver.
    incoming: Air,
    /// The next byte of `incoming`.
    incoming_index: usize,

    /// Time since the last byte boundary.
    elapsed_ns: u64,
}

impl Default for Rfm12bModel {
    fn default() -> Self {
        Self::new()
    }
}

impl Rfm12bModel {
    /// Creates a model fresh out of power-on reset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            configuration: Configuration::new(),
            power: PowerManagement::new(),
            rate: DataRate::new(),
            fifo_mode: FifoReset::new(),
            sync: SyncPattern::new(),
            spi_index: 0,
            spi_high: 0,
            spi_response: 0,
            por: true,
            overrun: false,
            tx_ready: false,
            tx_current: TxWrite::new().t(),
            tx_next: None,
            sent: Air::new(),
            fifo: [0; FIFO_CAPACITY],
            fifo_len: 0,
            previous: 0,
            synchronized: false,
            incoming: Air::new(),
            incoming_index: 0,
            elapsed_ns: 0,
        }
    }

    /// The bytes of the last or current transmission, with preamble and synchron pattern.
    #[must_use]
    pub fn transmitted(&self) -> &[u8] {
        self.sent.as_slice()
    }

    /// Sends bytes to the receiver, from now on and at the configured bit rate.
    ///
    /// Replaces bytes that are still on their way. Bytes beyond [`AIR_CAPACITY`] are lost.
    pub fn inject(&mut self, bytes: &[u8]) {
        self.incoming = Air::new();
        self.incoming_index = 0;
        for &byte in bytes {
            self.incoming.push(byte);
        }
    }

    /// Receives a byte from the air at once. It is lost if the receiver is off.
    pub fn receive(&mut self, byte: u8) {
        if !self.is_receiving() || !self.configuration.ef() || !self.fifo_mode.ff() {
            return;
        }

        if self.synchronized || self.fifo_mode.al() {
            self.push_fifo(byte);
        } else {
            let first_matches = self.fifo_mode.sp() || self.previous == SYNC_BYTE_1;
            self.synchronized = first_matches && byte == self.sync.b();
            self.previous = byte;
        }
    }

    /// Whether the transmitter is on.
    #[must_use]
    pub fn is_transmitting(&self) -> bool {
        self.power.et() && !self.power.er() && self.configuration.el()
    }

    /// Whether the receiver is on.
    #[must_use]
    pub fn is_receiving(&self) -> bool {
        self.power.er()
    }

    /// The last Power Management command.
    #[must_use]
    pub fn power(&self) -> PowerManagement {
        self.power
    }

    /// The level of the `nIRQ` pin: `false` signals an interrupt.
    #[must_use]
    pub fn irq_pin(&self) -> bool {
        let status = self.status();
        !(status.ready() || status.por() || status.overrun())
    }

    /// Starts an SPI transaction.
    pub fn spi_select(&mut self) {
        self.spi_index = 0;
        self.spi_response = self.status().into();
    }

    /// The byte that the model shifts out during the next [`Self::spi_transfer`].
    #[must_use]
    pub fn spi_output(&self) -> u8 {
        let response = self.spi_response.to_be_bytes();
        response.get(self.spi_index).copied().unwrap_or(0)
    }

    /// Exchanges one SPI byte. The model ignores bytes after the first word.
    pub fn spi_transfer(&mut self, mosi: u8) -> u8 {
        let miso = self.spi_output();

        match self.spi_index {
            0 => {
                self.spi_high = mosi;

                if u16::from_be_bytes([mosi, 0]) == FifoRead::OPCODE {
                    // An empty FIFO reads as 0, not as the byte popped last.
                    let byte = if self.fifo_len > 0 { self.fifo[0] } else { 0 };
                    self.spi_response = u16::from(byte);
                }
            }
            1 => self.execute(u16::from_be_bytes([self.spi_high, mosi])),
            _ => return miso,
        }

        self.spi_index = self.spi_index.saturating_add(1);
        miso
    }

    /// Advances the time by `ns` nanoseconds.
    pub fn advance_ns(&mut self, ns: u64) {
        self.elapsed_ns = self.elapsed_ns.saturating_add(ns);

        while self.elapsed_ns >= self.byte_ns() {
            self.elapsed_ns = self.elapsed_ns.saturating_sub(self.byte_ns());
            self.transmit_byte();
            self.receive_byte();
        }
    }

    /// The duration of one byte at the configured bit rate.
    fn byte_ns(&self) -> u64 {
        // One bit lasts 29 * (R + 1) periods of 100 ns, times 8 if `cs` is set.
        let per_step = if self.rate.cs() {
            8 * BYTE_NS_PER_STEP
        } else {
            BYTE_NS_PER_STEP
        };

        u64::from(self.rate.r())
            .saturating_add(1)
            .saturating_mul(per_step)
    }

    /// The current status word.
    fn status(&self) -> Status {
        let ready = if self.is_receiving() {
            self.fifo_len > 0 && self.fifo_len.saturating_mul(8) >= usize::from(self.fifo_mode.f())
        } else {
            self.is_transmitting() && self.tx_ready
        };

        Status::new()
            .with_ready(ready)
            .with_por(self.por)
            .with_overrun(self.overrun)
            .with_ffem(self.fifo_len == 0)
    }

    /// Executes a command word.
    fn execute(&mut self, word: u16) {
        // The fixed bits of the commands that the model implements lie in the first byte.
        match word & 0xFF00 {
            SOFTWARE_RESET if !self.fifo_mode.dr() => *self = Self::new(),
            Configuration::OPCODE => self.configuration = (word & 0xFF).into(),
            PowerManagement::OPCODE => self.set_power((word & 0xFF).into()),
            DataRate::OPCODE => self.rate = (word & 0xFF).into(),
            FifoReset::OPCODE => self.set_fifo_mode((word & 0xFF).into()),
            SyncPattern::OPCODE => self.sync = (word & 0xFF).into(),
            TxWrite::OPCODE => {
                self.tx_next = Some(word.to_be_bytes()[1]);
                self.tx_ready = false;
            }
            FifoRead::OPCODE => self.pop_fifo(),
            _ if word & 0x8000 == 0 => {
                self.por = false;
                // An underrun stays until the transmitter is off.
                self.overrun &= self.is_transmitting();
            }
            _ => {}
        }
    }

    /// Switches the receiver and the transmitter.
    fn set_power(&mut self, power: PowerManagement) {
        let was_transmitting = self.is_transmitting();
        let was_receiving = self.is_receiving();
        self.power = power;

        if self.is_transmitting() && !was_transmitting {
            // Both TX registers start with AAh.
            self.tx_current = TxWrite::new().t();
            self.tx_next = Some(TxWrite::new().t());
            self.sent = Air::new();
            self.elapsed_ns = 0;
        }

        if self.is_transmitting() != was_transmitting || self.is_receiving() != was_receiving {
            self.tx_ready = false;
            self.overrun = false;
        }
    }

    /// Applies the FIFO mode. Clearing `ff` empties the FIFO and drops the synchronization.
    fn set_fifo_mode(&mut self, mode: FifoReset) {
        self.fifo_mode = mode;

        if !mode.ff() {
            self.fifo_len = 0;
            self.synchronized = false;
            self.previous = 0;
        }
    }

    /// Removes the oldest byte from the FIFO.
    fn pop_fifo(&mut self) {
        self.fifo[0] = self.fifo[1];
        self.fifo_len = self.fifo_len.saturating_sub(1);
    }

    /// Completes the byte on the air and loads the next one.
    fn transmit_byte(&mut self) {
        if !self.is_transmitting() {
            return;
        }

        self.sent.push(self.tx_current);
        self.overrun |= self.tx_next.is_none();
        self.tx_current = self.tx_next.take().unwrap_or(TxWrite::new().t());
        self.tx_ready = true;
    }

    /// Receives the next injected byte.
    fn receive_byte(&mut self) {
        if let Some(&byte) = self.incoming.as_slice().get(self.incoming_index) {
            self.incoming_index = self.incoming_index.saturating_add(1);
            self.receive(byte);
        }
    }

    /// Adds a received byte to the FIFO.
    fn push_fifo(&mut self, byte: u8) {
        if let Some(slot) = self.fifo.get_mut(self.fifo_len) {
            *slot = byte;
            self.fifo_len = self.fifo_len.saturating_add(1);
        } else {
            self.overrun = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Rfm12bModel;
    use rfm12b_commands::{
        Command, CommandWord, Configuration, FifoRead, FifoReset, PowerManagement,
    };

    /// Sends one command word over SPI and returns the second response byte.
    fn send(model: &mut Rfm12bModel, word: u16) -> u8 {
        let [high, low] = word.to_be_bytes();
        model.spi_select();
        model.spi_transfer(high);
        model.spi_transfer(low)
    }

    #[test]
    fn empty_fifo_reads_zero() {
        let mut model = Rfm12bModel::new();
        send(&mut model, Configuration::new().with_ef(true).word());
        send(&mut model, PowerManagement::new().with_er(true).word());
        send(
            &mut model,
            FifoReset::new().with_ff(true).with_al(true).word(),
        );
        model.receive(0x5A);
        model.receive(0xA5);

        assert_eq!(send(&mut model, FifoRead::OPCODE), 0x5A);
        assert_eq!(send(&mut model, FifoRead::OPCODE), 0xA5);
        assert_eq!(send(&mut model, FifoRead::OPCODE), 0);
    }
}
