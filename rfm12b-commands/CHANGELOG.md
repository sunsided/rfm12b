# Changelog

All notable changes to this project will be documented in this file.
This project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/sunsided/rfm12b/compare/rfm12b-commands-v0.1.3...rfm12b-commands-v0.2.0) - 2026-12-05

Renamed from `rfm12b-registers`; the history below is the history of `rfm12b-registers`.

### Changed

- [**breaking**] The crate is renamed from `rfm12b-registers` to `rfm12b-commands`
  (`rfm12b_registers` to `rfm12b_commands`). The RFM12B takes commands, not registers.
- [**breaking**] The commands build on `hardware-commands` instead of `hardware-registers`.
  Each command implements `Command<Opcode = u16>`; `OPCODE` holds the fixed bits that
  `Register::COMMAND` held before. Commands with parameters implement `ToBits<Target = u16>`
  as before.
- [**breaking**] `Status` and `FifoRead` implement `Query<Opcode = u16, Raw = u16>` with
  `Response = Self` instead of `ReadableRegister`.
- [**breaking**] The new `CommandWord` trait replaces `Register`, `ReadableRegister` and
  `WritableRegister`. `CommandWord::word` replaces `WritableRegister::command`. A blanket
  implementation covers every command with parameters.
- [**breaking**] The commands no longer implement the `hardware-registers` traits
  (`HardwareRegister`, `hardware_registers::Register`, `SPIRegister`,
  `WritableHardwareRegister`). The prelude exports `Command`, `CommandWord`, `Query`,
  `FromBits`, `ToBits` and `TryFromBits`; the crate root re-exports the same traits.
- `Frequency::hz` checks its arithmetic. The result is unchanged for every valid input.

### Fixed

- `ToBits::to_bits` returns only the parameter bits of a command. A command built from a raw
  word with set padding bits (`Frequency::from(0x4000)`) no longer changes the fixed bits of
  `CommandWord::word`, which could turn it into a different command.

## [0.1.3] - 2026-12-03

[0.1.3]: https://github.com/sunsided/rfm12b/releases/tag/v0.1.3

No changes. Released together with `rfm12b`.

## [0.1.2] - 2026-12-03

[0.1.2]: https://github.com/sunsided/rfm12b/releases/tag/v0.1.2

### Fixed

- The docs of `Status` described wrongly which bits a read clears.
- The docs of `Pll` explain why bit 4 is always 1.

## [0.1.1] - 2026-12-03

[0.1.1]: https://github.com/sunsided/rfm12b/releases/tag/v0.1.1

No changes. Released together with `rfm12b`.

## [0.1.0] - 2026-12-03

[0.1.0]: https://github.com/sunsided/rfm12b/releases/tag/v0.1.0

### Added

- All RFM12B commands as typed registers, with conversions for frequency, bit rate and deviation.
