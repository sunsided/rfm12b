//! Wokwi custom chip wrapping the `rfm12b-sim` behavioral model.
//!
//! Pins: `VDD`, `GND`, `SDI`, `SDO`, `SCK`, `nSEL` (SPI mode 0) and `nIRQ`.
//!
//! All chips in a project share one radio channel: each chip receives what the others transmit.
//! This works because Wokwi runs all instances of a chip in the same memory.

use rfm12b_sim::Rfm12bModel;
use std::cell::RefCell;
use std::ffi::{CString, c_void};
use wokwi_chip_ll::*;

/// The time step of the model between SPI transfers, in microseconds.
const TICK_US: u32 = 50;

/// The state of one chip.
struct Chip {
    /// The radio.
    model: Rfm12bModel,
    /// The SPI peripheral of the simulator.
    spi: SPIDevId,
    /// The `nSEL` pin.
    select: PinId,
    /// The `nIRQ` pin.
    irq: PinId,
    /// The byte the simulator exchanges; boxed, so its address stays put while the chip moves.
    buffer: Box<[u8; 1]>,
    /// The simulation time of the last update.
    last_ns: f64,
}

thread_local! {
    /// All chips of the project. The `user_data` of a callback is the index of its chip.
    static CHIPS: RefCell<Vec<Chip>> = const { RefCell::new(Vec::new()) };
}

/// Runs `f` with all chips and the index that `user_data` holds.
fn with_chips<R>(user_data: *mut c_void, f: impl FnOnce(&mut [Chip], usize) -> R) -> R {
    CHIPS.with(|chips| f(&mut chips.borrow_mut(), user_data.addr()))
}

/// Converts a string for the simulator.
fn cstr(s: &str) -> CString {
    CString::new(s).expect("no interior NUL")
}

impl Chip {
    /// Sets the `nIRQ` pin to the level of the model.
    fn update_irq(&self) {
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
}

/// Advances a chip to the simulation time. The other chips receive what it transmitted.
fn update(chips: &mut [Chip], index: usize) {
    let (before, rest) = chips.split_at_mut(index);
    let [chip, after @ ..] = rest else {
        return;
    };

    // SAFETY: Plain query of the simulator clock.
    let now = unsafe { getSimNanos() };
    let delta = (now - chip.last_ns).max(0.0);
    let sent = chip.model.transmitted().len();
    chip.last_ns = now;
    chip.model.advance_ns(delta as u64);
    chip.update_irq();

    for &byte in &chip.model.transmitted()[sent..] {
        for other in before.iter_mut().chain(after.iter_mut()) {
            other.model.receive(byte);
            other.update_irq();
        }
    }
}

/// Called after each SPI byte and after `spiStop`.
extern "C" fn on_spi_done(user_data: *mut c_void, buffer: *mut u8, count: u32) {
    with_chips(user_data, |chips, index| {
        update(chips, index);
        let chip = &mut chips[index];

        if count > 0 {
            // SAFETY: The simulator hands back our own buffer with one valid byte.
            chip.model.spi_transfer(unsafe { *buffer });
            chip.update_irq();
        }

        // SAFETY: The pin ID was obtained from the simulator in `chipInit`.
        if unsafe { pinRead(chip.select) } == LOW {
            chip.start_spi();
        }
    });
}

/// Called when `nSEL` changes.
extern "C" fn on_select_change(user_data: *mut c_void, _pin: PinId, value: u32) {
    if value == LOW {
        with_chips(user_data, |chips, index| {
            update(chips, index);
            chips[index].model.spi_select();
            chips[index].start_spi();
        });
    } else {
        let spi = with_chips(user_data, |chips, index| chips[index].spi);
        // The simulator may call `on_spi_done` from here, so the chips must not be borrowed.
        // SAFETY: The device ID was obtained from the simulator in `chipInit`.
        unsafe { spiStop(spi) };
    }
}

/// Called every [`TICK_US`].
extern "C" fn on_tick(user_data: *mut c_void) {
    with_chips(user_data, update);
}

/// Entry point called by the simulator.
#[unsafe(no_mangle)]
pub extern "C" fn chipInit() {
    let user_data = std::ptr::without_provenance(CHIPS.with(|chips| chips.borrow().len()));

    // SAFETY: All pointers passed to the simulator are valid for the duration of each
    // call; configs are copied by the simulator. Init functions are only called here.
    unsafe {
        let select = pinInit(cstr("nSEL").as_ptr(), INPUT_PULLUP);
        let irq = pinInit(cstr("nIRQ").as_ptr(), OUTPUT_LOW);
        let sck = pinInit(cstr("SCK").as_ptr(), INPUT);
        let mosi = pinInit(cstr("SDI").as_ptr(), INPUT);
        let miso = pinInit(cstr("SDO").as_ptr(), INPUT);

        let spi = spiInit(&SPIConfig {
            user_data,
            sck,
            mosi,
            miso,
            mode: 0,
            done: on_spi_done,
        });

        pinWatch(
            select,
            &WatchConfig {
                user_data,
                edge: BOTH,
                pin_change: on_select_change,
            },
        );

        let tick_timer = timerInit(&TimerConfig {
            user_data,
            callback: on_tick,
        });

        let chip = Chip {
            model: Rfm12bModel::new(),
            spi,
            select,
            irq,
            buffer: Box::new([0]),
            last_ns: getSimNanos(),
        };
        CHIPS.with(|chips| chips.borrow_mut().push(chip));

        timerStart(tick_timer, TICK_US, true);
        debugPrint(cstr("rfm12b: chip initialized").as_ptr());
    }
}
