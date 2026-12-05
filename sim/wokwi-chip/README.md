# RFM12B Wokwi custom chip

Wraps the [`rfm12b-sim`](https://github.com/sunsided/rfm12b/tree/main/rfm12b-sim) model into a
[Wokwi custom chip](https://docs.wokwi.com/chips-api/getting-started).

```sh
./build.sh   # produces rfm12b.chip.wasm next to rfm12b.chip.json
```

Reference it from a project's `wokwi.toml` and add a `chip-rfm12b` part to `diagram.json`:

```toml
[[chip]]
name = 'rfm12b'
binary = '../../sim/wokwi-chip/rfm12b.chip.wasm'
```

| Pin | Function |
|-----|----------|
| `SDI`, `SDO`, `SCK`, `nSEL` | SPI, mode 0 |
| `nIRQ` | Interrupt request, active low |
| `VDD`, `GND` | Power; not modelled |

All `chip-rfm12b` parts in a project share one radio channel: each chip receives what the others
transmit. Carrier frequency, range and collisions are not modelled.
