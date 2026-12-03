//! Async driver on `embedded-hal-async`.
//!
//! Mirrors the blocking [`Rfm12b`](crate::Rfm12b). Both are generated from the same source.
//!
//! ## Cancellation
//!
//! A dropped `transmit` or `transmit_frame` future leaves the transmitter on. A dropped
//! `receive` or `receive_frame` future leaves the receiver on. Call [`Rfm12b::idle`] after
//! you cancel one of them, or use the timeout of the receive functions instead.

use embassy_futures::select::{Either, select};
use embedded_hal_async::delay::DelayNs;
use embedded_hal_async::digital::Wait;

/// Waits until `irq` is low. Returns `false` after `timeout_ms` milliseconds.
async fn wait_for_low<IRQ, D>(
    irq: &mut IRQ,
    delay: &mut D,
    timeout_ms: Option<u32>,
) -> Result<bool, IRQ::Error>
where
    IRQ: Wait,
    D: DelayNs,
{
    let Some(timeout_ms) = timeout_ms else {
        return irq.wait_for_low().await.map(|()| true);
    };

    match select(irq.wait_for_low(), delay.delay_ms(timeout_ms)).await {
        Either::First(result) => result.map(|()| true),
        Either::Second(()) => Ok(false),
    }
}

crate::driver::define_driver!(
    embedded_hal_async::spi::SpiDevice,
    Wait,
    DelayNs,
    "Async RFM12B driver.",
    [async],
    [.await]
);
