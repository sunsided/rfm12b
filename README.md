# HopeRF RFM12B FSK Transceiver

[![Build Status](https://github.com/sunsided/rfm12b/workflows/Rust/badge.svg)](https://github.com/sunsided/rfm12b/actions)
[![codecov](https://codecov.io/gh/sunsided/rfm12b/graph/badge.svg)](https://codecov.io/gh/sunsided/rfm12b)

> Platform-agnostic Rust support for the HopeRF RFM12B transceiver for 433, 868 and 915 MHz.

> **Status:** the async driver exchanged packets between two RFM12B modules at 434 MHz and
> 9.6 kbit/s. The blocking driver, higher bit rates and the `JeeLib` format are tested against a
> behavioral model of the chip only.

| Crate                                  | Description                                                    |
|----------------------------------------|----------------------------------------------------------------|
| [`rfm12b-registers`](rfm12b-registers) | A typed map of the RFM12B's commands.                          |
| [`rfm12b`](rfm12b)                     | A blocking and async driver with pluggable packet formats.     |
| [`rfm12b-sim`](rfm12b-sim)             | A behavioral model for tests and emulation.                    |

HopeRF discontinued the RFM12B in 2024. These crates are for existing modules.

## Example on hardware

[`mkr-rfm12b`](https://github.com/sunsided/mkr-rfm12b) sends packets between two RFM12B modules on an Arduino MKR WiFi 1010.

## Emulation

The model in `rfm12b-sim` runs behind fake `embedded-hal` devices in host tests and as a
[Wokwi](https://wokwi.com) custom chip in [`sim/wokwi-chip`](sim/wokwi-chip/README.md). The
[ESP32-C3 example](examples/esp32c3/README.md) sends packets from one radio to another.

**[Try it in the browser](https://wokwi.com/projects/482413866370444289)**: the
[Arduino version](examples/arduino-esp32c3/README.md) on wokwi.com.

```sh
task ci           # all checks and tests
task wokwi:test   # needs wokwi-cli and WOKWI_CLI_TOKEN
```

## Releasing

Both crates share one version. From `main`, with the changes listed under
`## [Unreleased]` in each crate's `CHANGELOG.md`:

```sh
cargo release <patch|minor|major>            # dry run
cargo release <patch|minor|major> --execute
```

This pushes the tag `vX.Y.Z`. The release workflow then publishes both crates to crates.io and
creates a GitHub Release with the `.crate` files and the Wokwi chip.

## License

Copyright © 2026 Markus Mayer

Triple licensed under your choice of either of:

- European Union Public Licence, Version 1.2, ([LICENSE-EUPL](LICENSE-EUPL)
  or https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12)
- Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)
