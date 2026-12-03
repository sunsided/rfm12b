// RFM12B demo for the Wokwi web editor (Arduino, ESP32-C3).
//
// Sends four raw bytes per second from one RFM12B to another. One ESP32-C3 drives both.
// Wiring: both radios share SCK = GPIO4, SDI = GPIO5 and SDO = GPIO10. The sender uses
// nSEL = GPIO6 and nIRQ = GPIO7, the receiver nSEL = GPIO3 and nIRQ = GPIO1.

#include <SPI.h>

constexpr int PIN_SCK = 4;
constexpr int PIN_SDI = 5;
constexpr int PIN_SDO = 10;

struct Radio {
  int nsel;
  int nirq;
};

constexpr Radio SENDER = { 6, 7 };
constexpr Radio RECEIVER = { 3, 1 };

constexpr uint16_t CMD_STATUS = 0x0000;
constexpr uint16_t CMD_TX_WRITE = 0xB800;
constexpr uint16_t CMD_FIFO_READ = 0xB000;
constexpr uint16_t CMD_IDLE = 0x8209;        // ex, dc
constexpr uint16_t CMD_TRANSMIT = 0x8229;    // et, ex, dc
constexpr uint16_t CMD_RECEIVE = 0x8289;     // er, ex, dc
constexpr uint16_t CMD_FIFO_STOP = 0xCA81;   // 8 bits, dr
constexpr uint16_t CMD_FIFO_START = 0xCA83;  // 8 bits, ff, dr
constexpr uint16_t CMD_TX_REG_ON = 0x80D7;   // el, ef, 433 MHz, 12 pF
constexpr uint16_t CMD_TX_REG_OFF = 0x8057;  // ef, 433 MHz, 12 pF
constexpr uint16_t STATUS_READY = 0x8000;
constexpr uint16_t STATUS_OVERRUN = 0x2000;  // TX underrun or RX overflow

constexpr uint32_t TIMEOUT_MS = 500;

// Preamble, synchron pattern, payload and a dummy byte.
const uint8_t FRAME[] = { 0xAA, 0x2D, 0xD4, 'p', 'i', 'n', 'g', 0xAA };
constexpr size_t PAYLOAD_SIZE = 4;

uint16_t command(const Radio &radio, uint16_t word) {
  SPI.beginTransaction(SPISettings(2000000, MSBFIRST, SPI_MODE0));
  digitalWrite(radio.nsel, LOW);
  uint16_t response = SPI.transfer16(word);
  digitalWrite(radio.nsel, HIGH);
  SPI.endTransaction();
  return response;
}

void idle(const Radio &radio) {
  command(radio, CMD_IDLE);
  command(radio, CMD_TX_REG_OFF);
  command(radio, CMD_FIFO_STOP);
}

void init(const Radio &radio) {
  // Clears the power-on reset event. The first transfer can be garbled, so read twice.
  command(radio, CMD_STATUS);
  command(radio, CMD_STATUS);
  idle(radio);
  command(radio, 0xA640);  // 434 MHz
  command(radio, 0xC623);  // 9.6 kbit/s
  command(radio, 0x94A2);  // VDI output, 134 kHz, 0 dB, -91 dBm
  command(radio, 0xC2AC);  // automatic clock recovery, digital filter
  command(radio, 0xCED4);  // synchron pattern 2DD4h
  command(radio, 0xC483);  // AFC while receiving
  command(radio, 0x9850);  // 90 kHz deviation, full power
}

// Returns the status if the radio requests attention, otherwise 0.
uint16_t poll(const Radio &radio) {
  return digitalRead(radio.nirq) == LOW ? command(radio, CMD_STATUS) : 0;
}

// Sends FRAME and receives its payload at the same time.
void exchange(uint8_t *payload, bool &sent, bool &received) {
  size_t txCount = 0;
  size_t rxCount = 0;
  bool failed = false;
  sent = false;

  command(RECEIVER, CMD_RECEIVE);
  command(RECEIVER, CMD_FIFO_START);
  command(SENDER, CMD_TX_REG_ON);
  command(SENDER, CMD_TRANSMIT);

  const uint32_t start = millis();
  while (!failed && (!sent || rxCount < PAYLOAD_SIZE) && millis() - start < TIMEOUT_MS) {
    const uint16_t tx = sent ? 0 : poll(SENDER);
    if (tx & STATUS_READY) {
      if (txCount < sizeof(FRAME)) {
        command(SENDER, CMD_TX_WRITE | FRAME[txCount++]);
      } else {
        idle(SENDER);
        sent = true;
      }
    }

    const uint16_t rx = rxCount < PAYLOAD_SIZE ? poll(RECEIVER) : 0;
    if (rx & STATUS_READY) {
      payload[rxCount++] = command(RECEIVER, CMD_FIFO_READ) & 0xFF;
    }

    failed = (tx | rx) & STATUS_OVERRUN;
  }

  idle(SENDER);
  idle(RECEIVER);
  sent = sent && !failed;
  received = rxCount == PAYLOAD_SIZE && !failed;
}

void setup() {
  Serial.begin(115200);
  for (const Radio &radio : { SENDER, RECEIVER }) {
    pinMode(radio.nsel, OUTPUT);
    digitalWrite(radio.nsel, HIGH);
    pinMode(radio.nirq, INPUT);
  }
  SPI.begin(PIN_SCK, PIN_SDO, PIN_SDI, -1);

  delay(100);  // power-on reset
  init(SENDER);
  init(RECEIVER);
  Serial.println("RFM12B init ok");
}

void loop() {
  uint8_t payload[PAYLOAD_SIZE];
  bool sent, received;
  exchange(payload, sent, received);

  Serial.println(sent ? "sent: ping" : "send failed");

  if (received) {
    Serial.print("received: ");
    Serial.write(payload, PAYLOAD_SIZE);
    Serial.println();
  } else {
    Serial.println("receive failed");
  }

  delay(1000);
}
