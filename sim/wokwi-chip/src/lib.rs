//! Wokwi custom chip wrapping the `rfm12b-sim` behavioral model.
//!
//! Pins: `VDD`, `GND`, `SDI`, `SDO`, `SCK`, `nSEL` (SPI mode 0) and `nIRQ`.
//!
//! Wokwi chips share no radio channel, so the chip also plays the remote station: it sends
//! each transmission back after [`ECHO_DELAY_US`].

use rfm12b_sim::Rfm12bModel;
use std::cell::RefCell;
use std::ffi::{CString, c_void};
use wokwi_chip_ll::*;

/// The time step of the model between SPI transfers, in microseconds.
const TICK_US: u32 = 50;

/// The pause between a transmission and its echo, in microseconds.
const ECHO_DELAY_US: u32 = 5_000;

/// The state of the chip.
struct Chip {
    /// The radio.
    model: Rfm12bModel,
    /// The SPI peripheral of the simulator.
    spi: SPIDevId,
    /// The `nSEL` pin.
    select: PinId,
    /// The `nIRQ` pin.
    irq: PinId,
    /// The timer that starts the echo.
    echo_timer: TimerId,
    /// The byte the simulator exchanges; boxed, so its address stays put while the chip moves.
    buffer: Box<[u8; 1]>,
    /// The simulation time of the last update.
    last_ns: f64,
}

thread_local! {
    /// The chip, set by [`chipInit`].
    static CHIP: RefCell<Option<Chip>> = const { RefCell::new(None) };
}

/// Runs `f` with the chip.
fn with_chip<R>(f: impl FnOnce(&mut Chip) -> R) -> R {
    CHIP.with(|chip| f(chip.borrow_mut().as_mut().expect("chipInit not called")))
}

/// Converts a string for the simulator.
fn cstr(s: &str) -> CString {
    CString::new(s).expect("no interior NUL")
}

impl Chip {
    /// Advances the model to the simulation time and updates `nIRQ`.
    fn update(&mut self) {
        // SAFETY: Plain query of the simulator clock.
        let now = unsafe { getSimNanos() };
        let delta = (now - self.last_ns).max(0.0);
        self.last_ns = now;
        self.model.advance_ns(delta as u64);

        let level = if self.model.irq_pin() { HIGH } else { LOW };
        // SAFETY: The pin ID was obtained from the simulator in `chipInit`.
        unsafe { pinWrite(self.irq, level) };
    }

    /// Offers the next byte to the SPI controller.
    ///
    /// Transfers are one byte long, since the second byte can depend on the first.
    fn start_spi(&mut self) {
        self.buffer[0] = self.model.spi_output();
        // SAFETY: The buffer is boxed and owned by the chip, which lives for the whole
        // simulation, so the pointer stays valid until the simulator calls `on_spi_done`.
        unsafe { spiStart(self.spi, self.buffer.as_ptr(), 1) };
    }

    /// Handles a byte from the SPI controller.
    fn receive(&mut self, byte: u8) {
        let was_transmitting = self.model.is_transmitting();
        self.model.spi_transfer(byte);

        if was_transmitting && !self.model.is_transmitting() {
            // SAFETY: The timer ID was obtained from the simulator in `chipInit`.
            unsafe { timerStart(self.echo_timer, ECHO_DELAY_US, false) };
        }
    }
}

/// Called after each SPI byte and after `spiStop`.
extern "C" fn on_spi_done(_: *mut c_void, buffer: *mut u8, count: u32) {
    with_chip(|chip| {
        chip.update();

        if count > 0 {
            // SAFETY: The simulator hands back our own buffer with one valid byte.
            chip.receive(unsafe { *buffer });
            chip.update();
        }

        // SAFETY: The pin ID was obtained from the simulator in `chipInit`.
        if unsafe { pinRead(chip.select) } == LOW {
            chip.start_spi();
        }
    });
}

/// Called when `nSEL` changes.
extern "C" fn on_select_change(_: *mut c_void, _pin: PinId, value: u32) {
    if value == LOW {
        with_chip(|chip| {
            chip.update();
            chip.model.spi_select();
            chip.start_spi();
        });
    } else {
        let spi = with_chip(|chip| chip.spi);
        // The simulator may call `on_spi_done` from here, so the chip must not be borrowed.
        // SAFETY: The device ID was obtained from the simulator in `chipInit`.
        unsafe { spiStop(spi) };
    }
}

/// Called every [`TICK_US`].
extern "C" fn on_tick(_: *mut c_void) {
    with_chip(Chip::update);
}

/// Sends the last transmission back.
extern "C" fn on_echo(_: *mut c_void) {
    with_chip(|chip| {
        chip.update();
        let frame = chip.model.transmitted().to_vec();
        chip.model.inject(&frame);
    });
}

/// Entry point called by the simulator.
#[unsafe(no_mangle)]
pub extern "C" fn chipInit() {
    // SAFETY: All pointers passed to the simulator are valid for the duration of each
    // call; configs are copied by the simulator. Init functions are only called here.
    unsafe {
        let select = pinInit(cstr("nSEL").as_ptr(), INPUT_PULLUP);
        let irq = pinInit(cstr("nIRQ").as_ptr(), OUTPUT_LOW);
        let sck = pinInit(cstr("SCK").as_ptr(), INPUT);
        let mosi = pinInit(cstr("SDI").as_ptr(), INPUT);
        let miso = pinInit(cstr("SDO").as_ptr(), INPUT);

        let spi = spiInit(&SPIConfig {
            user_data: std::ptr::null(),
            sck,
            mosi,
            miso,
            mode: 0,
            done: on_spi_done,
        });

        pinWatch(
            select,
            &WatchConfig {
                user_data: std::ptr::null(),
                edge: BOTH,
                pin_change: on_select_change,
            },
        );

        let tick_timer = timerInit(&TimerConfig {
            user_data: std::ptr::null(),
            callback: on_tick,
        });
        let echo_timer = timerInit(&TimerConfig {
            user_data: std::ptr::null(),
            callback: on_echo,
        });

        let chip = Chip {
            model: Rfm12bModel::new(),
            spi,
            select,
            irq,
            echo_timer,
            buffer: Box::new([0]),
            last_ns: getSimNanos(),
        };
        CHIP.with(|c| *c.borrow_mut() = Some(chip));

        timerStart(tick_timer, TICK_US, true);
        debugPrint(cstr("rfm12b: chip initialized").as_ptr());
    }
}
