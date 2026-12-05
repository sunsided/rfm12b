//! Driver tests against the behavioral model.
//!
//! Every test runs against the blocking driver and, with the `async` feature, against the
//! async driver. Test bodies call the driver through `aw!(…)`, which awaits the call in the
//! async variant.

use core::cell::RefCell;
use embedded_hal::spi::Operation;
use rfm12b::{Band, Config, Error, FrameError, Framing, Header, JeeLib, JeePacket, LengthCrc};
use rfm12b_sim::{FakeDelay, FakeIrq, FakeSpi, Rfm12bModel};

/// [`LengthCrc`] on a slow host: each byte costs 1 ms, while the radio needs 162 µs.
struct Slow<'a>(&'a RefCell<Rfm12bModel>);

impl Framing for Slow<'_> {
    type Packet<'a> = &'a [u8];

    fn encode<'a>(&'a self, packet: &'a [u8]) -> Result<impl Iterator<Item = u8> + 'a, FrameError> {
        Ok(packet
            .iter()
            .copied()
            .inspect(|_| self.0.borrow_mut().advance_ns(1_000_000)))
    }

    fn frame_len(&self, received: &[u8]) -> Result<Option<usize>, FrameError> {
        if !received.is_empty() {
            self.0.borrow_mut().advance_ns(1_000_000);
        }

        LengthCrc.frame_len(received)
    }

    fn decode<'a>(&self, frame: &'a [u8]) -> Result<&'a [u8], FrameError> {
        LengthCrc.decode(frame)
    }
}

/// An SPI device that sends the very first bit as `1`, as seen with an ESP32-C3.
struct GarbledStart<'a> {
    /// The device.
    spi: FakeSpi<'a>,
    /// No transfer took place yet.
    first: bool,
}

impl<'a> GarbledStart<'a> {
    /// Creates a device for a model.
    fn new(model: &'a RefCell<Rfm12bModel>) -> Self {
        Self {
            spi: FakeSpi::new(model),
            first: true,
        }
    }

    /// Garbles the first transfer.
    fn garble(&mut self, operations: &mut [Operation<'_, u8>]) {
        if let (true, [Operation::TransferInPlace([byte, ..]), ..]) = (self.first, operations) {
            *byte |= 0x80;
        }

        self.first = false;
    }
}

impl embedded_hal::spi::ErrorType for GarbledStart<'_> {
    type Error = embedded_hal::spi::ErrorKind;
}

impl embedded_hal::spi::SpiDevice for GarbledStart<'_> {
    fn transaction(&mut self, operations: &mut [Operation<'_, u8>]) -> Result<(), Self::Error> {
        self.garble(operations);
        embedded_hal::spi::SpiDevice::transaction(&mut self.spi, operations)
    }
}

#[cfg(feature = "async")]
impl embedded_hal_async::spi::SpiDevice for GarbledStart<'_> {
    async fn transaction(
        &mut self,
        operations: &mut [Operation<'_, u8>],
    ) -> Result<(), Self::Error> {
        self.garble(operations);
        embedded_hal_async::spi::SpiDevice::transaction(&mut self.spi, operations).await
    }
}

/// Sends the last transmission of the model back to it.
fn echo(model: &RefCell<Rfm12bModel>) {
    let sent = model.borrow().transmitted().to_vec();
    model.borrow_mut().inject(&sent);
}

/// Checks that transmitter and receiver are off and no interrupt is pending.
fn assert_idle(model: &RefCell<Rfm12bModel>) {
    let model = model.borrow();
    assert!(
        !model.is_transmitting() && !model.is_receiving() && model.irq_pin(),
        "radio should be idle without a pending interrupt"
    );
}

/// Creates a driver for a model.
macro_rules! radio {
    ($model:ident) => {
        Driver::new(
            FakeSpi::new(&$model),
            FakeIrq::new(&$model),
            FakeDelay::new(&$model),
            Config::new(Band::Mhz433),
        )
    };
}

/// Defines each test once per driver API.
macro_rules! driver_tests {
    ($($name:ident $body:block)*) => {
        mod blocking {
            use super::*;
            use rfm12b::Rfm12b as Driver;

            macro_rules! aw {
                ($call:expr) => {
                    $call
                };
            }

            $(
                #[test]
                fn $name() $body
            )*
        }

        #[cfg(feature = "async")]
        mod asynchronous {
            use super::*;
            use rfm12b::asynch::Rfm12b as Driver;

            macro_rules! aw {
                ($call:expr) => {
                    $call.await
                };
            }

            $(
                #[test]
                fn $name() {
                    embassy_futures::block_on(async $body)
                }
            )*
        }
    };
}

driver_tests! {
    raw_bytes {
        let model = RefCell::new(Rfm12bModel::new());
        let mut radio = radio!(model);
        aw!(radio.init()).unwrap();
        assert_idle(&model);

        aw!(radio.transmit(b"hello")).unwrap();
        assert_eq!(model.borrow().transmitted(), b"\xAA\xAA\xAA\x2D\xD4hello");
        assert_idle(&model);

        echo(&model);
        let mut buffer = [0; 5];
        aw!(radio.receive(&mut buffer, Some(100))).unwrap();
        assert_eq!(&buffer, b"hello");
        assert_idle(&model);
    }

    length_crc {
        let model = RefCell::new(Rfm12bModel::new());
        let mut radio = radio!(model);
        aw!(radio.init()).unwrap();
        let mut buffer = [0; 64];

        for payload in [b"".as_slice(), b"ping"] {
            aw!(radio.transmit_frame(&LengthCrc, payload)).unwrap();
            echo(&model);
            let received = aw!(radio.receive_frame(&LengthCrc, &mut buffer, None)).unwrap();
            assert_eq!(received, payload);
        }

        assert_eq!(
            aw!(radio.transmit_frame(&LengthCrc, &[0; 256])),
            Err(Error::Frame(FrameError::PayloadTooLong))
        );
    }

    jeelib {
        let model = RefCell::new(Rfm12bModel::new());
        let mut radio = radio!(model);
        aw!(radio.init()).unwrap();

        let group = JeeLib::new(0xD4);
        let packet = JeePacket { header: Header::new().with_node(3), payload: b"hi" };
        aw!(radio.transmit_frame(&group, packet)).unwrap();
        assert_eq!(&model.borrow().transmitted()[5..], b"\x03\x02hi\x5A\x78");

        echo(&model);
        let mut buffer = [0; JeeLib::MAX_FRAME];
        assert_eq!(aw!(radio.receive_frame(&group, &mut buffer, None)), Ok(packet));

        // The CRC covers the group.
        echo(&model);
        assert_eq!(
            aw!(radio.receive_frame(&JeeLib::new(1), &mut buffer, None)),
            Err(Error::Frame(FrameError::Checksum))
        );
    }

    receive_timeout {
        let model = RefCell::new(Rfm12bModel::new());
        let mut radio = radio!(model);
        aw!(radio.init()).unwrap();
        let mut buffer = [0; 4];
        assert_eq!(aw!(radio.receive(&mut buffer, Some(10))), Err(Error::Timeout));
        assert_idle(&model);
    }

    other_sync_byte_is_ignored {
        let model = RefCell::new(Rfm12bModel::new());
        let mut radio = radio!(model);
        aw!(radio.init()).unwrap();
        model.borrow_mut().inject(b"\xAA\xAA\x2D\xD5data");
        let mut buffer = [0; 4];
        assert_eq!(aw!(radio.receive(&mut buffer, Some(10))), Err(Error::Timeout));

        let config = radio.config().with_sync_byte(0xD5);
        aw!(radio.configure(config)).unwrap();
        model.borrow_mut().inject(b"\xAA\xAA\x2D\xD5data");
        aw!(radio.receive(&mut buffer, Some(10))).unwrap();
        assert_eq!(&buffer, b"data");
    }

    damaged_and_oversized_frames {
        let model = RefCell::new(Rfm12bModel::new());
        let mut radio = radio!(model);
        aw!(radio.init()).unwrap();
        let mut buffer = [0; 16];

        for (frame, error) in [
            (b"\xAA\x2D\xD4\x02hi\x00\x00".as_slice(), FrameError::Checksum),
            (b"\xAA\x2D\xD4\xFFhi".as_slice(), FrameError::BufferTooSmall),
        ] {
            model.borrow_mut().inject(frame);
            let result = aw!(radio.receive_frame(&LengthCrc, &mut buffer, Some(10)));
            assert_eq!(result, Err(Error::Frame(error)));
            assert_idle(&model);
        }

        model.borrow_mut().inject(b"\xAA\x2D\xD4\x03\x43");
        assert_eq!(
            aw!(radio.receive_frame(&JeeLib::new(0xD4), &mut buffer, Some(10))),
            Err(Error::Frame(FrameError::PayloadTooLong))
        );
    }

    slow_host {
        let model = RefCell::new(Rfm12bModel::new());
        let mut radio = radio!(model);
        aw!(radio.init()).unwrap();
        assert_eq!(aw!(radio.transmit_frame(&Slow(&model), b"ping")), Err(Error::Underrun));
        assert_idle(&model);

        aw!(radio.transmit_frame(&LengthCrc, b"a longer payload")).unwrap();
        echo(&model);
        let mut buffer = [0; 64];
        assert_eq!(
            aw!(radio.receive_frame(&Slow(&model), &mut buffer, None)),
            Err(Error::Overflow)
        );
        assert_idle(&model);
    }

    reset_is_reported {
        let model = RefCell::new(Rfm12bModel::new());
        let mut radio = radio!(model);
        let mut buffer = [0; 4];

        // Without `init`, the power-on reset event is still pending.
        assert_eq!(aw!(radio.receive(&mut buffer, Some(10))), Err(Error::Reset));
        aw!(radio.init()).unwrap();
        assert_eq!(aw!(radio.receive(&mut buffer, Some(10))), Err(Error::Timeout));
    }

    stuck_interrupt_is_reported {
        let model = RefCell::new(Rfm12bModel::new());
        // The power-on reset event of the other model holds its nIRQ low.
        let other = RefCell::new(Rfm12bModel::new());
        let mut radio = Driver::new(
            FakeSpi::new(&model),
            FakeIrq::new(&other),
            FakeDelay::new(&model),
            Config::new(Band::Mhz433),
        );
        aw!(radio.init()).unwrap();
        assert_eq!(aw!(radio.receive(&mut [0; 4], None)), Err(Error::Unresponsive));
    }

    garbled_first_transfer_does_not_hide_the_reset {
        let model = RefCell::new(Rfm12bModel::new());
        let mut radio = Driver::new(
            GarbledStart::new(&model),
            FakeIrq::new(&model),
            FakeDelay::new(&model),
            Config::new(Band::Mhz433),
        );
        aw!(radio.init()).unwrap();
        aw!(radio.transmit(b"hello")).unwrap();
    }

    sleep_turns_the_oscillator_off {
        let model = RefCell::new(Rfm12bModel::new());
        let mut radio = radio!(model);
        aw!(radio.init()).unwrap();
        assert!(model.borrow().power().ex());
        aw!(radio.sleep()).unwrap();
        assert!(!model.borrow().power().ex());
    }
}
