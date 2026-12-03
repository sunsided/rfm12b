//! Blocking driver on `embedded-hal`.

use embedded_hal::delay::DelayNs;
use embedded_hal::digital::InputPin;

/// The interval between two reads of `nIRQ`, in microseconds.
///
/// One byte lasts 69 µs at the highest receive bit rate.
const POLL_US: u32 = 10;

/// Waits until `irq` is low. Returns `false` after `timeout_ms` milliseconds.
fn wait_for_low<IRQ, D>(
    irq: &mut IRQ,
    delay: &mut D,
    timeout_ms: Option<u32>,
) -> Result<bool, IRQ::Error>
where
    IRQ: InputPin,
    D: DelayNs,
{
    let mut remaining_us = timeout_ms.map(|ms| u64::from(ms) * 1_000);

    while irq.is_high()? {
        if let Some(remaining_us) = &mut remaining_us {
            if *remaining_us == 0 {
                return Ok(false);
            }

            *remaining_us = remaining_us.saturating_sub(u64::from(POLL_US));
        }

        delay.delay_us(POLL_US);
    }

    Ok(true)
}

crate::driver::define_driver!(
    embedded_hal::spi::SpiDevice,
    InputPin,
    DelayNs,
    "Blocking RFM12B driver.",
    [],
    []
);
