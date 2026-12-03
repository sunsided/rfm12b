//! [`fake_bus`] adapters for the [`Rfm12bModel`].

use crate::Rfm12bModel;
use core::cell::RefCell;
use core::convert::Infallible;
use fake_bus::embedded_hal::digital::{ErrorType, InputPin};
use fake_bus::embedded_hal_async::digital::Wait;
use fake_bus::{Clock, SpiTarget};

/// An SPI device (bus plus chip select) with an [`Rfm12bModel`] attached.
pub type FakeSpi<'a> = fake_bus::FakeSpi<'a, Rfm12bModel>;

/// A delay provider that advances the time of an [`Rfm12bModel`] instead of waiting.
pub type FakeDelay<'a> = fake_bus::FakeDelay<'a, Rfm12bModel>;

impl SpiTarget for Rfm12bModel {
    fn select(&mut self) {
        self.spi_select();
    }

    fn transfer(&mut self, mosi: u8) -> u8 {
        self.spi_transfer(mosi)
    }
}

impl Clock for Rfm12bModel {
    fn advance_ns(&mut self, ns: u64) {
        Rfm12bModel::advance_ns(self, ns);
    }
}

/// The time step of [`FakeIrq`] while it waits.
const WAIT_STEP_NS: u64 = 10_000;

/// The number of steps after which [`FakeIrq`] gives up: 100 ms.
const WAIT_STEPS: u32 = 10_000;

/// The `nIRQ` pin of an [`Rfm12bModel`].
///
/// The async wait advances the model's time until the pin has the wanted level. After 100 ms
/// it stays pending, so a concurrent timeout can win.
#[derive(Debug, Copy, Clone)]
pub struct FakeIrq<'a> {
    /// The model that drives the pin.
    model: &'a RefCell<Rfm12bModel>,
}

impl<'a> FakeIrq<'a> {
    /// Creates the pin of the specified model.
    #[must_use]
    pub fn new(model: &'a RefCell<Rfm12bModel>) -> Self {
        Self { model }
    }

    /// Advances the time until the pin has the specified level.
    async fn wait_for(&self, level: bool) {
        for _ in 0..WAIT_STEPS {
            if self.model.borrow().irq_pin() == level {
                return;
            }

            self.model.borrow_mut().advance_ns(WAIT_STEP_NS);
        }

        core::future::pending::<()>().await;
    }
}

impl ErrorType for FakeIrq<'_> {
    type Error = Infallible;
}

impl InputPin for FakeIrq<'_> {
    fn is_high(&mut self) -> Result<bool, Infallible> {
        Ok(self.model.borrow().irq_pin())
    }

    fn is_low(&mut self) -> Result<bool, Infallible> {
        Ok(!self.model.borrow().irq_pin())
    }
}

impl Wait for FakeIrq<'_> {
    async fn wait_for_high(&mut self) -> Result<(), Infallible> {
        self.wait_for(true).await;
        Ok(())
    }

    async fn wait_for_low(&mut self) -> Result<(), Infallible> {
        self.wait_for(false).await;
        Ok(())
    }

    async fn wait_for_rising_edge(&mut self) -> Result<(), Infallible> {
        self.wait_for(false).await;
        self.wait_for_high().await
    }

    async fn wait_for_falling_edge(&mut self) -> Result<(), Infallible> {
        self.wait_for(true).await;
        self.wait_for_low().await
    }

    async fn wait_for_any_edge(&mut self) -> Result<(), Infallible> {
        let level = self.model.borrow().irq_pin();
        self.wait_for(!level).await;
        Ok(())
    }
}
