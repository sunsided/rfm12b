# RFM12B Wokwi custom chip

Wraps the [`rfm12b-sim`](../../rfm12b-sim) model into a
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

Wokwi chips share no radio channel. The chip therefore sends each transmission back to its own
receiver after 5 ms.
