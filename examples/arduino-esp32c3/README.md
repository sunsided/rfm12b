# RFM12B demo for the Wokwi web editor

wokwi.com does not compile Rust online, so this demo uses an Arduino sketch. It sends raw bytes
and prints the echo of the simulated radio.

1. Start a new **ESP32-C3** Arduino project on wokwi.com.
2. Replace `sketch.ino` and `diagram.json` with the files from this directory.
3. Start the simulation.

`diagram.json` loads the chip from the GitHub Release 0.1.0, which must exist first.
