# Changelog

All notable changes to this project will be documented in this file.
This project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
