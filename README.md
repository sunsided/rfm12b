# HopeRF RFM12B FSK Transceiver

[![Build Status](https://github.com/sunsided/rfm12b/actions/workflows/ci.yml/badge.svg)](https://github.com/sunsided/rfm12b/actions/workflows/ci.yml)
[![codecov](https://codecov.io/gh/sunsided/rfm12b/graph/badge.svg)](https://codecov.io/gh/sunsided/rfm12b)

> Platform-agnostic Rust support for the HopeRF RFM12B transceiver for 433, 868 and 915 MHz.

> **Status:** the async driver exchanged packets between two RFM12B modules at 434 MHz and
> 9.6 kbit/s. The blocking driver, higher bit rates and the `JeeLib` format are tested against a
> behavioral model of the chip only.

| Crate                                  | Description                                                    |
|----------------------------------------|----------------------------------------------------------------|
| [`rfm12b-commands`](https://github.com/sunsided/rfm12b/tree/main/rfm12b-commands) | A typed map of the RFM12B's commands.                          |
| [`rfm12b`](https://github.com/sunsided/rfm12b/tree/main/rfm12b)                     | A blocking and async driver with pluggable packet formats.     |
| [`rfm12b-sim`](https://github.com/sunsided/rfm12b/tree/main/rfm12b-sim)             | A behavioral model for tests and emulation.                    |

HopeRF discontinued the RFM12B in 2024. These crates are for existing modules.

## Example on hardware

[`mkr-rfm12b`](https://github.com/sunsided/mkr-rfm12b) sends packets between two RFM12B modules on an Arduino MKR WiFi 1010.

## Emulation

The model in `rfm12b-sim` runs behind fake `embedded-hal` devices in host tests and as a
[Wokwi](https://wokwi.com) custom chip in [`sim/wokwi-chip`](https://github.com/sunsided/rfm12b/blob/main/sim/wokwi-chip/README.md). The
[ESP32-C3 example](https://github.com/sunsided/rfm12b/blob/main/examples/esp32c3/README.md) sends packets from one radio to another.

**[Try it in the browser](https://wokwi.com/projects/482413866370444289)**: the
[Arduino version](https://github.com/sunsided/rfm12b/blob/main/examples/arduino-esp32c3/README.md) on wokwi.com.

```sh
task ci           # all checks, tests, fuzz build and Kani proofs
task wokwi:test   # needs wokwi-cli and WOKWI_CLI_TOKEN
```

## Contributing

See [CONTRIBUTING.md](https://github.com/sunsided/rfm12b/blob/main/CONTRIBUTING.md) for the
setup, the code style and the branch and commit rules. [release-plz](https://release-plz.dev/)
does the releases: both crates share one version, `rfm12b` gets the `vX.Y.Z` tag, and the
GitHub Release of `rfm12b` carries the Wokwi chip.

## License

Copyright © 2026 Markus Mayer

Triple licensed under your choice of either of:

- European Union Public Licence, Version 1.2, ([LICENSE-EUPL](https://github.com/sunsided/rfm12b/blob/main/LICENSE-EUPL)
  or https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12)
- Apache License, Version 2.0, ([LICENSE-APACHE](https://github.com/sunsided/rfm12b/blob/main/LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](https://github.com/sunsided/rfm12b/blob/main/LICENSE-MIT) or http://opensource.org/licenses/MIT)
