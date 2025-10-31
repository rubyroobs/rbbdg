//! # Tufty2040 Demo Example
//!
//! Draws a circle on the LCD screen and then blinks the user LED on the Tufty 2040.
//!
//! See the `Cargo.toml` file for Copyright and licence details.

#![no_std]
#![no_main]

use pimoroni_tufty2040 as tufty;

// The macro for our start-up function
use tufty::entry;

// GPIO traits
use embedded_hal::digital::{OutputPin, PinState};

// PWM duty cycles
use embedded_hal::pwm::SetDutyCycle;

// Ensure we halt the program on panic (if we don't mention this crate it won't
// be linked)
use panic_halt as _;

// A shorter alias for the Hardware Abstraction Layer, which provides
// higher-level drivers.
use tufty::hal;

// A shorter alias for the Peripheral Access Crate, which provides low-level
// register access
use hal::pac;

use hal::clocks::ClockSource;
use hal::gpio::{FunctionPio0, PullNone};
use hal::Clock;
use hal::Timer;

use tufty::DummyPin;

use embedded_graphics::draw_target::DrawTarget;
use embedded_graphics::geometry::Point;
use embedded_graphics::pixelcolor::{Rgb565, RgbColor};
use embedded_graphics::primitives::{Circle, Primitive, PrimitiveStyleBuilder};
use embedded_graphics::Drawable;
use embedded_hal::delay::DelayNs;
use st7789::ST7789;

const COLOR_MAIN_BACKGROUND: Rgb565 = Rgb565::new(4, 7, 6); // #241b30
const COLOR_MAIN_LINK: Rgb565 = Rgb565::new(31, 0, 30); // #ff00f6

#[entry]
fn main() -> ! {
    // Grab our singleton objects
    let mut pac = pac::Peripherals::take().unwrap();
    let cp = pac::CorePeripherals::take().unwrap();

    // Set up the watchdog driver - needed by the clock setup code
    let mut watchdog = hal::Watchdog::new(pac.WATCHDOG);

    // Configure the clocks
    //
    // The default is to generate a 125 MHz system clock
    let clocks = hal::clocks::init_clocks_and_plls(
        tufty::XOSC_CRYSTAL_FREQ,
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    )
    .ok()
    .unwrap();

    // The single-cycle I/O block controls our GPIO pins
    let sio = hal::Sio::new(pac.SIO);

    // Set the pins up according to their function on this particular board
    let pins = tufty::Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );

    // Configure the timer peripheral for our blinky delay
    let mut timer = Timer::new(pac.TIMER, &mut pac.RESETS, &clocks);

    let mut delay = cortex_m::delay::Delay::new(cp.SYST, clocks.system_clock.get_freq().to_Hz());

    let mut pwm_slices = hal::pwm::Slices::new(pac.PWM, &mut pac.RESETS);
    let pwm = &mut pwm_slices.pwm1;
    pwm.set_ph_correct();
    pwm.enable();
    let lcd_backlight = &mut pwm.channel_a;
    lcd_backlight.output_to(pins.lcd_backlight);

    // Set the LED to be an output
    let mut led_pin = pins.led.into_push_pull_output();

    pins.lcd_rd.into_push_pull_output_in_state(PinState::High);

    let display_data = {
        use hal::dma::DMAExt;
        use hal::pio::PIOExt;

        let dma = pac.DMA.split(&mut pac.RESETS);
        let (mut pio, sm0, _, _, _) = pac.PIO0.split(&mut pac.RESETS);

        let wr = pins.lcd_wr.reconfigure::<FunctionPio0, PullNone>();
        let d0 = pins.lcd_db0.reconfigure::<FunctionPio0, PullNone>();
        pins.lcd_db1.reconfigure::<FunctionPio0, PullNone>();
        pins.lcd_db2.reconfigure::<FunctionPio0, PullNone>();
        pins.lcd_db3.reconfigure::<FunctionPio0, PullNone>();
        pins.lcd_db4.reconfigure::<FunctionPio0, PullNone>();
        pins.lcd_db5.reconfigure::<FunctionPio0, PullNone>();
        pins.lcd_db6.reconfigure::<FunctionPio0, PullNone>();
        pins.lcd_db7.reconfigure::<FunctionPio0, PullNone>();

        tufty::PioDataLines::new(
            &mut pio,
            clocks.system_clock.freq(),
            wr.id(),
            d0.id(),
            sm0,
            dma.ch0,
        )
    };

    let display_interface = tufty::ParallelDisplayInterface::new(
        pins.lcd_cs.into_push_pull_output_in_state(PinState::High),
        pins.lcd_dc.into_push_pull_output_in_state(PinState::High),
        display_data,
    );

    let mut display = ST7789::new(display_interface, DummyPin, 240, 320);
    display.init(&mut delay).unwrap();
    display.clear(COLOR_MAIN_BACKGROUND).unwrap();

    let style = PrimitiveStyleBuilder::default()
        .fill_color(COLOR_MAIN_LINK)
        .build();
    Circle::new(Point::new(50, 50), 10)
        .into_styled(style)
        .draw(&mut display)
        .unwrap();

    // Blink the LED at 1 Hz
    loop {
        led_pin.set_high().unwrap();
        lcd_backlight.set_duty_cycle_percent(25).unwrap();
        timer.delay_ms(5000);

        led_pin.set_low().unwrap();
        lcd_backlight.set_duty_cycle_percent(100).unwrap();
        timer.delay_ms(5000);
    }
}
