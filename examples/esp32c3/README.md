# RFM12B on ESP32-C3

Sends `ping` once per second with the blocking `rfm12b` driver and prints the answer.

| ESP32-C3 | RFM12B |
|----------|--------|
| GPIO4    | SCK    |
| GPIO5    | SDI    |
| GPIO6    | nSEL   |
| GPIO7    | nIRQ   |
| GPIO10   | SDO    |

## Run in Wokwi

```sh
task wokwi:test   # from the repository root
```

The simulated radio echoes each packet.

## Run on hardware

```sh
cargo run --release   # uses espflash
```

Connect an antenna first. Without a second station that answers, the example prints
`receive failed`.
