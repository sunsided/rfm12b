# RFM12B on ESP32-C3

Sends `ping` once per second from one RFM12B to another. One ESP32-C3 drives both with the async
`rfm12b` driver, since both radios need service at the same time.

| ESP32-C3 | Sender | Receiver |
|----------|--------|----------|
| GPIO4    | SCK    | SCK      |
| GPIO5    | SDI    | SDI      |
| GPIO10   | SDO    | SDO      |
| GPIO6    | nSEL   |          |
| GPIO7    | nIRQ   |          |
| GPIO3    |        | nSEL     |
| GPIO1    |        | nIRQ     |

## Run in Wokwi

```sh
task wokwi:test   # from the repository root
```

## Run on hardware

```sh
cargo run --release   # uses espflash
```

Connect an antenna to each radio first.
