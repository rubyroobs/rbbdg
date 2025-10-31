//! # Tufty2040 Demo Example
//!
//! Draws a circle on the LCD screen and then blinks the user LED on the Tufty 2040.
//!
//! See the `Cargo.toml` file for Copyright and licence details.

#![no_std]
#![no_main]

use embedded_graphics::prelude::RgbColor;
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

use hal::gpio::{FunctionPio0, PullNone};
use hal::Clock;
use hal::Timer;

use mipidsi::interface::{Generic8BitBus, ParallelInterface};
use mipidsi::{models::ST7789, options::ColorInversion, Builder};
use tufty::DummyPin;

use embedded_graphics::draw_target::DrawTarget;
use embedded_graphics::geometry::Point;
use embedded_graphics::pixelcolor::{BinaryColor, Rgb565};
use embedded_graphics::primitives::{Circle, Primitive, PrimitiveStyleBuilder};
use embedded_graphics::Drawable;
use embedded_hal::delay::DelayNs;

use u8g2_fonts::{
    types::{FontColor, HorizontalAlignment, VerticalPosition},
    FontRenderer,
};

macro_rules! font_definitions {
    ( $($fontname:ident),* $(,)? ) => {
        $(
            pub struct $fontname;
            impl u8g2_fonts::Font for $fontname {
                const DATA: &'static [u8] = include_bytes!(concat!(stringify!($fontname), ".u8g2font"));
            }
        )*
    };
}

font_definitions!(u8g2_cherish24);

const COLOR_MAIN_BACKGROUND: Rgb565 = Rgb565::new(4, 7, 6); // #241b30
const COLOR_MAIN_LINK: Rgb565 = Rgb565::new(31, 0, 30); // #ff00f6

const W: i32 = 320;
const H: i32 = 240;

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

    let mut delay = DelayCompat(cortex_m::delay::Delay::new(
        cp.SYST,
        clocks.system_clock.freq().to_Hz(),
    ));

    let mut pwm_slices = hal::pwm::Slices::new(pac.PWM, &mut pac.RESETS);
    let pwm = &mut pwm_slices.pwm1;
    pwm.set_ph_correct();
    pwm.enable();
    let lcd_backlight = &mut pwm.channel_a;
    lcd_backlight.output_to(pins.lcd_backlight);
    lcd_backlight.set_duty_cycle_percent(25).unwrap();

    // Set the LED to be an output
    let mut led_pin = pins.led.into_push_pull_output();

    let rst = pins.lcd_cs.into_push_pull_output_in_state(PinState::High);
    let wr = pins.lcd_wr.into_push_pull_output_in_state(PinState::High);
    let dc = pins.lcd_dc.into_push_pull_output();

    let lcd_d0 = pins.lcd_db0.into_push_pull_output();
    let lcd_d1 = pins.lcd_db1.into_push_pull_output();
    let lcd_d2 = pins.lcd_db2.into_push_pull_output();
    let lcd_d3 = pins.lcd_db3.into_push_pull_output();
    let lcd_d4 = pins.lcd_db4.into_push_pull_output();
    let lcd_d5 = pins.lcd_db5.into_push_pull_output();
    let lcd_d6 = pins.lcd_db6.into_push_pull_output();
    let lcd_d7 = pins.lcd_db7.into_push_pull_output();

    // Define the parallel bus with the previously defined parallel port pins
    let bus = Generic8BitBus::new((
        lcd_d0, lcd_d1, lcd_d2, lcd_d3, lcd_d4, lcd_d5, lcd_d6, lcd_d7,
    ));

    // Define the display interface from a generic 8 bit bus, a Data/Command select pin and a write enable pin
    let di = ParallelInterface::new(bus, dc, wr);

    // Define the display from the display bus, set the color order as Bgr and initialize it with
    // the delay struct and the reset pin
    let mut display = Builder::new(ST7789, di)
        .display_size(W as u16, H as u16)
        .invert_colors(ColorInversion::Inverted)
        .init(&mut delay)
        .unwrap();

    display.clear(COLOR_MAIN_BACKGROUND).unwrap();

    let style = PrimitiveStyleBuilder::default()
        .fill_color(COLOR_MAIN_LINK)
        .build();
    Circle::new(Point::new(50, 50), 10)
        .into_styled(style)
        .draw(&mut display)
        .unwrap();

    let font = FontRenderer::new::<u8g2_cherish24>();
    let text = "embedded-graphics";

    font.render_aligned(
        text,
        Point::new(50, 50),
        VerticalPosition::Baseline,
        HorizontalAlignment::Center,
        FontColor::Transparent(Rgb565::WHITE),
        &mut display,
    )
    .unwrap();

    // Blink the LED at 1 Hz
    loop {
        led_pin.set_high().unwrap();
        timer.delay_ms(15000);

        led_pin.set_low().unwrap();
        timer.delay_ms(15000);
    }
}

struct DelayCompat(cortex_m::delay::Delay);

impl embedded_hal::delay::DelayNs for DelayCompat {
    fn delay_ns(&mut self, mut ns: u32) {
        while ns > 1000 {
            self.0.delay_us(1);
            ns = ns.saturating_sub(1000);
        }
    }

    fn delay_us(&mut self, us: u32) {
        self.0.delay_us(us);
    }
}
