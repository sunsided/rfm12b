//! The driver body, shared by the blocking and the async driver.
//!
//! [`define_driver!`] expands once with plain functions and once with `async` functions, and
//! inserts `.await` after every bus access and delay.

/// Defines the driver struct with its methods.
///
/// `$spi`, `$irq` and `$delay` are the bus traits, `$doc` is the struct documentation,
/// `$($async)?` is empty or `async`, and `$($await)*` is empty or `.await`. The calling module
/// provides `wait_for_low`.
macro_rules! define_driver {
    ($spi:path, $irq:path, $delay:path, $doc:literal, [$($async:tt)?], [$($await:tt)*]) => {
        use $crate::{BYTE_TIMEOUT_MS, Config, Error, FrameError, Framing, MAX_SPURIOUS, POWER_ON_MS, PREAMBLE};
        use rfm12b_commands::{
            CommandWord, FifoRead, FifoReset, LowDutyCycle, Pll, PowerManagement, Query, Status,
            SYNC_BYTE_1, TryFromBits, TxWrite,
        };

        #[doc = $doc]
        ///
        /// `SPI` is the SPI device in mode 0, `IRQ` the `nIRQ` pin, and `D` a delay provider.
        #[derive(Debug)]
        pub struct Rfm12b<SPI, IRQ, D> {
            /// The SPI device.
            spi: SPI,
            /// The `nIRQ` pin, active low.
            irq: IRQ,
            /// The delay provider.
            delay: D,
            /// The radio settings.
            config: Config,
        }

        impl<SPI, IRQ, D> Rfm12b<SPI, IRQ, D> {
            /// Creates a driver. Performs no bus access; call [`init`](Self::init) next.
            pub fn new(spi: SPI, irq: IRQ, delay: D, config: Config) -> Self {
                Self { spi, irq, delay, config }
            }

            /// Consumes the driver and returns the SPI device, the pin and the delay provider.
            pub fn release(self) -> (SPI, IRQ, D) {
                (self.spi, self.irq, self.delay)
            }

            /// The radio settings.
            pub fn config(&self) -> &Config {
                &self.config
            }
        }

        impl<SPI, IRQ, D> Rfm12b<SPI, IRQ, D>
        where
            SPI: $spi,
            IRQ: $irq,
            D: $delay,
        {
            /// Waits for the power-on reset to end and writes the configuration.
            ///
            /// Takes about 100 ms. Afterwards the radio is idle.
            ///
            /// # Errors
            /// - [`Error::Unresponsive`] if the radio does not leave the reset.
            /// - [`Error::Spi`] if the bus fails.
            pub $($async)? fn init(&mut self) -> Result<(), Error<SPI::Error, IRQ::Error>> {
                self.delay.delay_ms(POWER_ON_MS) $($await)*;
                // Some SPI controllers garble the first transfer after power-up.
                self.status() $($await)* ?;
                self.clear_reset() $($await)* ?;
                self.configure(self.config) $($await)*
            }

            /// Changes the radio settings. Afterwards the radio is idle.
            ///
            /// # Errors
            /// Returns [`Error::Spi`] if the bus fails.
            pub $($async)? fn configure(&mut self, config: Config) -> Result<(), Error<SPI::Error, IRQ::Error>> {
                self.config = config;
                self.idle() $($await)* ?;
                self.send(config.frequency) $($await)* ?;
                self.send(config.data_rate) $($await)* ?;
                self.send(config.receiver) $($await)* ?;
                self.send(config.data_filter) $($await)* ?;
                self.send(config.sync) $($await)* ?;
                self.send(config.afc) $($await)* ?;
                self.send(config.tx) $($await)* ?;
                self.send(Pll::new()) $($await)* ?;
                self.send(LowDutyCycle::new()) $($await)*
            }

            /// Turns the transmitter and the receiver off. The crystal oscillator stays on.
            ///
            /// # Errors
            /// Returns [`Error::Spi`] if the bus fails.
            pub $($async)? fn idle(&mut self) -> Result<(), Error<SPI::Error, IRQ::Error>> {
                self.send(PowerManagement::new().with_dc(true)) $($await)* ?;
                self.send(self.config.configuration.with_el(false).with_ef(true)) $($await)* ?;
                self.send(FifoReset::new().with_dr(true)) $($await)*
            }

            /// Turns all blocks off, including the crystal oscillator.
            ///
            /// The next transmission or reception wakes the radio up. The oscillator then needs
            /// up to 7 ms to start.
            ///
            /// # Errors
            /// Returns [`Error::Spi`] if the bus fails.
            pub $($async)? fn sleep(&mut self) -> Result<(), Error<SPI::Error, IRQ::Error>> {
                self.idle() $($await)* ?;
                self.send(PowerManagement::new().with_dc(true).with_ex(false)) $($await)*
            }

            /// Transmits raw bytes after a preamble and the synchron pattern.
            ///
            /// Afterwards the radio is idle, also after an error.
            ///
            /// # Errors
            /// - [`Error::Underrun`] if the host was too slow for the bit rate.
            /// - [`Error::Timeout`] if the radio does not request data.
            /// - [`Error::Reset`] or [`Error::Unresponsive`] if the radio does not work properly.
            /// - [`Error::Spi`] or [`Error::Irq`] if the bus or the pin fails.
            pub $($async)? fn transmit(&mut self, bytes: &[u8]) -> Result<(), Error<SPI::Error, IRQ::Error>> {
                self.transmit_bytes(bytes.iter().copied()) $($await)*
            }

            /// Transmits a packet in the specified format.
            ///
            /// # Errors
            /// Returns [`Error::Frame`] if the format cannot hold the packet, and the errors of
            /// [`transmit`](Self::transmit).
            pub $($async)? fn transmit_frame<'a, F: Framing>(
                &mut self,
                framing: &'a F,
                packet: F::Packet<'a>,
            ) -> Result<(), Error<SPI::Error, IRQ::Error>> {
                let bytes = framing.encode(packet).map_err(Error::Frame)?;
                self.transmit_bytes(bytes) $($await)*
            }

            /// Receives raw bytes after the synchron pattern until `buffer` is full.
            ///
            /// `timeout_ms` limits the wait for the first byte; `None` waits forever. The radio
            /// cannot tell where a transmission ends, so a `buffer` that is longer than the
            /// transmission ends with noise. Afterwards the radio is idle, also after an error.
            ///
            /// # Errors
            /// - [`Error::Timeout`] if no byte arrives in time.
            /// - [`Error::Overflow`] if the host was too slow for the bit rate.
            /// - [`Error::Reset`] or [`Error::Unresponsive`] if the radio does not work properly.
            /// - [`Error::Spi`] or [`Error::Irq`] if the bus or the pin fails.
            pub $($async)? fn receive(
                &mut self,
                buffer: &mut [u8],
                timeout_ms: Option<u32>,
            ) -> Result<(), Error<SPI::Error, IRQ::Error>> {
                let len = buffer.len();
                self.receive_bytes(buffer, timeout_ms, |_| Ok(Some(len))) $($await)* ?;
                Ok(())
            }

            /// Receives a packet in the specified format.
            ///
            /// `buffer` must hold the whole frame, including length and checksum. The packet
            /// borrows from it. `timeout_ms` limits the wait for the first byte; `None` waits
            /// forever.
            ///
            /// # Errors
            /// Returns [`Error::Frame`] if the frame is damaged or does not fit into `buffer`, and
            /// the errors of [`receive`](Self::receive).
            pub $($async)? fn receive_frame<'a, F: Framing>(
                &mut self,
                framing: &F,
                buffer: &'a mut [u8],
                timeout_ms: Option<u32>,
            ) -> Result<F::Packet<'a>, Error<SPI::Error, IRQ::Error>> {
                let len = self
                    .receive_bytes(buffer, timeout_ms, |received| framing.frame_len(received)) $($await)* ?;
                let frame = buffer.get(..len).ok_or(Error::Frame(FrameError::BufferTooSmall))?;
                framing.decode(frame).map_err(Error::Frame)
            }

            /// Reads the status word. This clears the latched events.
            ///
            /// # Errors
            /// Returns [`Error::Spi`] if the bus fails.
            pub $($async)? fn status(&mut self) -> Result<Status, Error<SPI::Error, IRQ::Error>> {
                self.query::<Status>() $($await)*
            }

            /// Sends a query and decodes the word that the radio shifts out at the same time.
            ///
            /// Only [`Status`] and [`FifoRead`] are queries.
            ///
            /// # Errors
            /// Returns [`Error::Spi`] if the bus fails.
            pub $($async)? fn query<Q>(&mut self) -> Result<Q::Response, Error<SPI::Error, IRQ::Error>>
            where
                Q: Query<Opcode = u16, Raw = u16>,
                Q::Response: TryFromBits<u16, Error = core::convert::Infallible>,
            {
                let mut word = Q::OPCODE.to_be_bytes();
                self.spi.transfer_in_place(&mut word) $($await)* .map_err(Error::Spi)?;
                let Ok(response) = Q::decode(&u16::from_be_bytes(word));
                Ok(response)
            }

            /// Sends a command.
            ///
            /// The driver does not track these commands. [`configure`](Self::configure) and
            /// [`idle`](Self::idle) overwrite the settings that they cover.
            ///
            /// # Errors
            /// Returns [`Error::Spi`] if the bus fails.
            pub $($async)? fn send<C: CommandWord>(
                &mut self,
                command: C,
            ) -> Result<(), Error<SPI::Error, IRQ::Error>> {
                let word = command.word().to_be_bytes();
                self.spi.write(&word) $($await)* .map_err(Error::Spi)
            }

            /// Reads the status until the power-on reset event is clear.
            $($async)? fn clear_reset(&mut self) -> Result<(), Error<SPI::Error, IRQ::Error>> {
                for _ in 0..MAX_SPURIOUS {
                    if !self.status() $($await)* ?.por() {
                        return Ok(());
                    }
                }

                Err(Error::Unresponsive)
            }

            /// Transmits bytes and returns to idle.
            $($async)? fn transmit_bytes(
                &mut self,
                bytes: impl Iterator<Item = u8>,
            ) -> Result<(), Error<SPI::Error, IRQ::Error>> {
                let result = self.feed_transmitter(bytes) $($await)*;
                let idle = self.idle() $($await)*;
                result.and(idle)
            }

            /// Turns the transmitter on and feeds it (datasheet page 30).
            $($async)? fn feed_transmitter(
                &mut self,
                bytes: impl Iterator<Item = u8>,
            ) -> Result<(), Error<SPI::Error, IRQ::Error>> {
                self.send(self.config.configuration.with_el(true).with_ef(true)) $($await)* ?;
                self.send(PowerManagement::new().with_dc(true).with_et(true)) $($await)* ?;

                // The last byte is a dummy: the radio turns off while it is on the air.
                let frame = [PREAMBLE, SYNC_BYTE_1, self.config.sync.b()]
                    .into_iter()
                    .chain(bytes)
                    .chain([PREAMBLE]);

                for byte in frame {
                    self.wait_until_ready(Some(BYTE_TIMEOUT_MS), Error::Underrun) $($await)* ?;
                    self.send(TxWrite::new().with_t(byte)) $($await)* ?;
                }

                self.wait_until_ready(Some(BYTE_TIMEOUT_MS), Error::Underrun) $($await)*
            }

            /// Receives a frame and returns to idle. Returns the length of the frame.
            ///
            /// `frame_len` returns the length once the received bytes determine it.
            $($async)? fn receive_bytes(
                &mut self,
                buffer: &mut [u8],
                timeout_ms: Option<u32>,
                frame_len: impl Fn(&[u8]) -> Result<Option<usize>, FrameError>,
            ) -> Result<usize, Error<SPI::Error, IRQ::Error>> {
                let result = self.drain_receiver(buffer, timeout_ms, frame_len) $($await)*;
                let idle = self.idle() $($await)*;
                result.and_then(|len| idle.map(|()| len))
            }

            /// Turns the receiver on and reads the FIFO until the frame is complete.
            $($async)? fn drain_receiver(
                &mut self,
                buffer: &mut [u8],
                timeout_ms: Option<u32>,
                frame_len: impl Fn(&[u8]) -> Result<Option<usize>, FrameError>,
            ) -> Result<usize, Error<SPI::Error, IRQ::Error>> {
                // A rising edge of `ff` restarts the synchron pattern recognition.
                self.send(FifoReset::new().with_dr(true)) $($await)* ?;
                self.send(PowerManagement::new().with_dc(true).with_er(true)) $($await)* ?;
                self.send(FifoReset::new().with_dr(true).with_ff(true)) $($await)* ?;

                let mut received = 0;
                let mut timeout_ms = timeout_ms;

                loop {
                    let received_bytes = buffer.get(..received).ok_or(Error::Frame(FrameError::BufferTooSmall))?;
                    let len = frame_len(received_bytes).map_err(Error::Frame)?;

                    if len.is_some_and(|len| len > buffer.len()) {
                        return Err(Error::Frame(FrameError::BufferTooSmall));
                    }

                    if let Some(len) = len.filter(|&len| received >= len) {
                        return Ok(len);
                    }

                    let Some(slot) = buffer.get_mut(received) else {
                        return Err(Error::Frame(FrameError::BufferTooSmall));
                    };

                    self.wait_until_ready(timeout_ms, Error::Overflow) $($await)* ?;
                    *slot = self.query::<FifoRead>() $($await)* ?.data();
                    received = received.saturating_add(1);
                    timeout_ms = Some(BYTE_TIMEOUT_MS);
                }
            }

            /// Waits until the TX register or the RX FIFO is ready.
            ///
            /// Returns `overrun` if the host was too slow.
            $($async)? fn wait_until_ready(
                &mut self,
                timeout_ms: Option<u32>,
                overrun: Error<SPI::Error, IRQ::Error>,
            ) -> Result<(), Error<SPI::Error, IRQ::Error>> {
                for _ in 0..MAX_SPURIOUS {
                    let low = wait_for_low(&mut self.irq, &mut self.delay, timeout_ms) $($await)*;

                    if !low.map_err(Error::Irq)? {
                        return Err(Error::Timeout);
                    }

                    let status = self.status() $($await)* ?;

                    if status.por() {
                        return Err(Error::Reset);
                    }

                    if status.overrun() {
                        return Err(overrun);
                    }

                    if status.ready() {
                        return Ok(());
                    }
                }

                Err(Error::Unresponsive)
            }
        }
    };
}

pub(crate) use define_driver;
