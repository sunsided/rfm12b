# HopeRF RFM12B Commands

[![Crates.io][crates-image]][crates-link]
[![Docs][docs-image]][docs-link]
[![Build Status][build-image]][build-link]
[![Safety Dance][safety-image]][safety-link]
![MSRV][msrv-image]
[![EUPL 1.2 licensed][license-eupl-image]][license-eupl-link]
[![Apache 2.0 licensed][license-apache-image]][license-apache-link]
[![MIT licensed][license-mit-image]][license-mit-link]

> A typed map of the HopeRF RFM12B transceiver's command set.

Formerly [`rfm12b-registers`](https://crates.io/crates/rfm12b-registers).

> **Status:** the async driver exchanged packets between two RFM12B modules at 434 MHz and
> 9.6 kbit/s. The blocking driver, higher bit rates and the `JeeLib` format are tested against a
> behavioral model of the chip only.

Each RFM12B command is one 16-bit word of fixed bits and parameter bits. This crate models them
as commands with named fields, built on
[`hardware-commands`](https://crates.io/crates/hardware-commands). The defaults are the
power-on values of the datasheet.

```rust
use rfm12b_commands::{Band, CommandWord, Frequency};

let frequency = Frequency::from_hz(Band::Mhz433, 434_000_000).unwrap();
assert_eq!(frequency.word(), 0xA640);
```

See also the [`rfm12b`](https://crates.io/crates/rfm12b) driver.

## License

Copyright © 2026 Markus Mayer

Triple licensed under your choice of either of:

- European Union Public Licence, Version 1.2, ([LICENSE-EUPL](https://github.com/sunsided/rfm12b/blob/main/LICENSE-EUPL)
  or https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12)
- Apache License, Version 2.0, ([LICENSE-APACHE](https://github.com/sunsided/rfm12b/blob/main/LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](https://github.com/sunsided/rfm12b/blob/main/LICENSE-MIT) or http://opensource.org/licenses/MIT)

[crates-image]: https://img.shields.io/crates/v/rfm12b-commands
[crates-link]: https://crates.io/crates/rfm12b-commands
[docs-image]: https://docs.rs/rfm12b-commands/badge.svg
[docs-link]: https://docs.rs/rfm12b-commands/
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
