# Changelog

All notable changes to this project will be documented in this file.
This project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-03

[0.1.0]: https://github.com/sunsided/rfm12b/releases/tag/v0.1.0

### Added

- Blocking driver on `embedded-hal` and async driver on `embedded-hal-async` (`async` feature).
- Raw transfers, and the packet formats `LengthCrc` and `JeeLib` on the `Framing` trait.
