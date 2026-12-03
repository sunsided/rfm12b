// RFM12B demo for the Wokwi web editor (Arduino, ESP32-C3).
//
// Sends four raw bytes per second and prints the answer. The RFM12B Wokwi chip sends each
// transmission back.
// Wiring: SCK = GPIO4, SDI = GPIO5, nSEL = GPIO6, nIRQ = GPIO7, SDO = GPIO10.

#include <SPI.h>

constexpr int PIN_SCK = 4;
constexpr int PIN_SDI = 5;
constexpr int PIN_NSEL = 6;
constexpr int PIN_NIRQ = 7;
constexpr int PIN_SDO = 10;

constexpr uint16_t CMD_STATUS = 0x0000;
constexpr uint16_t CMD_TX_WRITE = 0xB800;
constexpr uint16_t CMD_FIFO_READ = 0xB000;
constexpr uint16_t CMD_IDLE = 0x8209;         // ex, dc
constexpr uint16_t CMD_TRANSMIT = 0x8229;     // et, ex, dc
constexpr uint16_t CMD_RECEIVE = 0x8289;      // er, ex, dc
constexpr uint16_t CMD_FIFO_STOP = 0xCA81;    // 8 bits, dr
constexpr uint16_t CMD_FIFO_START = 0xCA83;   // 8 bits, ff, dr
constexpr uint16_t CMD_TX_REG_ON = 0x80D7;    // el, ef, 433 MHz, 12 pF
constexpr uint16_t CMD_TX_REG_OFF = 0x8057;   // ef, 433 MHz, 12 pF
constexpr uint16_t STATUS_READY = 0x8000;

constexpr size_t PAYLOAD_SIZE = 4;

uint16_t command(uint16_t word) {
  SPI.beginTransaction(SPISettings(2000000, MSBFIRST, SPI_MODE0));
  digitalWrite(PIN_NSEL, LOW);
  uint16_t response = SPI.transfer16(word);
  digitalWrite(PIN_NSEL, HIGH);
  SPI.endTransaction();
  return response;
}

// Waits until the TX register or the RX FIFO is ready.
bool waitUntilReady(uint32_t timeoutMs) {
  const uint32_t start = millis();
  while (millis() - start < timeoutMs) {
    if (digitalRead(PIN_NIRQ) == LOW && (command(CMD_STATUS) & STATUS_READY)) {
      return true;
    }
  }
  return false;
}

void idle() {
  command(CMD_IDLE);
  command(CMD_TX_REG_OFF);
  command(CMD_FIFO_STOP);
}

bool transmit(const uint8_t *payload) {
  // Preamble, synchron pattern, payload and a dummy byte.
  uint8_t frame[PAYLOAD_SIZE + 4] = { 0xAA, 0x2D, 0xD4 };
  memcpy(frame + 3, payload, PAYLOAD_SIZE);
  frame[PAYLOAD_SIZE + 3] = 0xAA;

  command(CMD_TX_REG_ON);
  command(CMD_TRANSMIT);

  bool ok = true;
  for (size_t i = 0; ok && i < sizeof(frame); i++) {
    ok = waitUntilReady(50);
    command(CMD_TX_WRITE | frame[i]);
  }
  ok = ok && waitUntilReady(50);

  idle();
  return ok;
}

bool receive(uint8_t *payload) {
  command(CMD_FIFO_STOP);
  command(CMD_RECEIVE);
  command(CMD_FIFO_START);

  bool ok = true;
  for (size_t i = 0; ok && i < PAYLOAD_SIZE; i++) {
    ok = waitUntilReady(500);
    payload[i] = command(CMD_FIFO_READ) & 0xFF;
  }

  idle();
  return ok;
}

void setup() {
  Serial.begin(115200);
  pinMode(PIN_NSEL, OUTPUT);
  digitalWrite(PIN_NSEL, HIGH);
  pinMode(PIN_NIRQ, INPUT);
  SPI.begin(PIN_SCK, PIN_SDO, PIN_SDI, -1);

  delay(100);  // power-on reset
  // Clears the power-on reset event. The first transfer can be garbled, so read twice.
  command(CMD_STATUS);
  command(CMD_STATUS);
  idle();
  command(0xA640);  // 434 MHz
  command(0xC606);  // 49.2 kbit/s
  command(0x94A2);  // VDI output, 134 kHz, 0 dB, -91 dBm
  command(0xC2AC);  // automatic clock recovery, digital filter
  command(0xCED4);  // synchron pattern 2DD4h
  command(0xC483);  // AFC while receiving
  command(0x9850);  // 90 kHz deviation, full power
  Serial.println("RFM12B init ok");
}

void loop() {
  uint8_t answer[PAYLOAD_SIZE];

  Serial.println(transmit((const uint8_t *)"ping") ? "sent: ping" : "send failed");

  if (receive(answer)) {
    Serial.print("received: ");
    Serial.write(answer, PAYLOAD_SIZE);
    Serial.println();
  } else {
    Serial.println("receive failed");
  }

  delay(1000);
}
