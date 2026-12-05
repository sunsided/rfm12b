# HopeRF RFM12B FSK Transceiver Driver

[![Crates.io][crates-image]][crates-link]
[![Docs][docs-image]][docs-link]
[![Build Status][build-image]][build-link]
[![Safety Dance][safety-image]][safety-link]
![MSRV][msrv-image]
[![EUPL 1.2 licensed][license-eupl-image]][license-eupl-link]
[![Apache 2.0 licensed][license-apache-image]][license-apache-link]
[![MIT licensed][license-mit-image]][license-mit-link]

> A platform-agnostic `no_std` driver for the HopeRF RFM12B, blocking and async.

> **Status:** the async driver exchanged packets between two RFM12B modules at 434 MHz and
> 9.6 kbit/s. The blocking driver, higher bit rates and the `JeeLib` format are tested against a
> behavioral model of the chip only.

```rust,ignore
use rfm12b::{Band, Config, LengthCrc, Rfm12b};

let mut radio = Rfm12b::new(spi, irq, delay, Config::new(Band::Mhz433));
radio.init()?;

radio.transmit_frame(&LengthCrc, b"ping")?;
let answer = radio.receive_frame(&LengthCrc, &mut buffer, Some(1_000))?;
```

The `async` feature adds the same API on `embedded-hal-async` in `rfm12b::asynch`.

For a complete firmware, see [`mkr-rfm12b`](https://github.com/sunsided/mkr-rfm12b): two RFM12B modules on an Arduino MKR WiFi 1010.

## Packet formats

The radio has no packet engine. Choose a format per call:

| Format | Use |
|--------|-----|
| `transmit`, `receive` | Raw bytes after the synchron pattern |
| `LengthCrc` | Length byte, up to 255 bytes of payload, CRC-16 |
| `JeeLib` | Compatible with the RF12 driver of JeeLib (JeeNode) |
| `impl Framing` | Your own protocol |

Not supported: group 0 and encryption of JeeLib, the packet format of LowPowerLab's RFM12B
library, listen before talk, the wake-up timer and low duty-cycle mode. `send` gives
access to all commands.

## Wiring

Connect `SDI`, `SDO`, `SCK`, `nSEL` and `nIRQ`. Use SPI mode 0 with at most 2.5 MHz.

The radio buffers two bytes at most, so the host must serve a byte every 162 µs at the default
49.2 kbit/s. Lower the bit rate if you see `Underrun` or `Overflow` errors.

You are responsible for the duty-cycle and power limits of your region.

## Sources

| Fact | Source |
|------|--------|
| Commands, timing, transmit and receive sequences | HopeRF RFM12B datasheet |
| Default radio settings and the `JeeLib` packet format | [JeeLib](https://github.com/jeelabs/jeelib) `RF12.cpp`, `RF12.h` |

No code was taken from JeeLib.

## License

Copyright © 2026 Markus Mayer

Triple licensed under your choice of either of:

- European Union Public Licence, Version 1.2, ([LICENSE-EUPL](https://github.com/sunsided/rfm12b/blob/main/LICENSE-EUPL)
  or https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12)
- Apache License, Version 2.0, ([LICENSE-APACHE](https://github.com/sunsided/rfm12b/blob/main/LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](https://github.com/sunsided/rfm12b/blob/main/LICENSE-MIT) or http://opensource.org/licenses/MIT)

[crates-image]: https://img.shields.io/crates/v/rfm12b
[crates-link]: https://crates.io/crates/rfm12b
[docs-image]: https://docs.rs/rfm12b/badge.svg
[docs-link]: https://docs.rs/rfm12b/
[build-image]: https://github.com/sunsided/rfm12b/actions/workflows/ci.yml/badge.svg
[build-link]: https://github.com/sunsided/rfm12b/actions/workflows/ci.yml
[safety-image]: https://img.shields.io/badge/unsafe-forbidden-success.svg
[safety-link]: https://github.com/rust-secure-code/safety-dance/
[msrv-image]: https://img.shields.io/badge/rustc-1.88+-blue.svg
[license-eupl-image]: https://img.shields.io/badge/license-EUPL_1.2-blue.svg
[license-eupl-link]: https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12
[license-apache-image]: https://img.shields.io/badge/license-Apache_2.0-blue.svg
[license-apache-link]: https://www.apache.org/licenses/LICENSE-2.0
[license-mit-image]: https://img.shields.io/badge/license-MIT-blue.svg
[license-mit-link]: https://opensource.org/licenses/MIT
