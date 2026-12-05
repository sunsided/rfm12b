# Changelog

All notable changes to this project will be documented in this file.
This project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/sunsided/rfm12b/compare/v0.1.3...v0.2.0) - 2026-12-05

### Changed

- [**breaking**] `Rfm12b::read_register::<R>()` is now `Rfm12b::query::<Q>()`. It takes a
  `hardware_commands::Query` (`Status` or `FifoRead`) and returns its response.
- [**breaking**] `Rfm12b::write_register(r)` is now `Rfm12b::send(c)`. It takes any
  `rfm12b_commands::CommandWord`.
- Both changes apply to the blocking and the async driver. They follow the move of
  `rfm12b-registers` from `hardware-registers` to `hardware-commands`.
- [**breaking**] The command crate is now `rfm12b-commands` (formerly `rfm12b-registers`).
- [**breaking**] The re-export `rfm12b::registers` is now `rfm12b::commands`. There is no
  alias for the old name.

## [0.1.3] - 2026-12-03

[0.1.3]: https://github.com/sunsided/rfm12b/releases/tag/v0.1.3

### Changed

- The README links an example firmware for the Arduino MKR WiFi 1010. The code is unchanged.

## [0.1.2] - 2026-12-03

[0.1.2]: https://github.com/sunsided/rfm12b/releases/tag/v0.1.2

### Changed

- The README reports the first hardware test: the async driver exchanged packets between two
  modules. The code is unchanged.

## [0.1.1] - 2026-12-03

[0.1.1]: https://github.com/sunsided/rfm12b/releases/tag/v0.1.1

### Changed

- The Wokwi chip of the GitHub Release connects all RFM12B parts in a project through one radio
  channel. It no longer echoes transmissions to itself. The driver is unchanged.

## [0.1.0] - 2026-12-03

[0.1.0]: https://github.com/sunsided/rfm12b/releases/tag/v0.1.0

### Added

- Blocking driver on `embedded-hal` and async driver on `embedded-hal-async` (`async` feature).
- Raw transfers, and the packet formats `LengthCrc` and `JeeLib` on the `Framing` trait.
