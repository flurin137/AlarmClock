#![no_std]
#![no_main]
#![allow(stable_features, unknown_lints, async_fn_in_trait)]

use defmt::info;
use embassy_executor::Spawner;
use embassy_rp::gpio::{Input, Level, Output, Pin, Pull};

use embassy_rp::spi;
use embassy_rp::spi::Spi;
use embassy_time::Timer;
use max7219::MAX7219;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let peripherals = embassy_rp::init(Default::default());

    Timer::after_millis(10).await;

    let button_pin = peripherals.PIN_13;
    let led_pin = peripherals.PIN_14;

    let mut config = spi::Config::default();
    config.frequency = 10_000_000;

    let asda = Output::new(peripherals.PIN_11, Level::Low);
    let cs = Output::new(peripherals.PIN_9, Level::Low);
    let sck = Output::new(peripherals.PIN_10, Level::Low);

    let mut display = MAX7219::from_pins(4, asda, cs, sck).unwrap();

    // make sure to wake the display up
    display.power_on().unwrap();
    // // write given octet of ASCII characters with dots specified by 3rd param bits
    display.write_str(0, b"pls help", 0b00100000).unwrap();
    // // set display intensity lower
    display.set_intensity(0, 0x1).unwrap();

    let io_future = async {
        let mut button = Input::new(button_pin, Pull::Up);
        let mut led = Output::new(led_pin, Level::Low);

        loop {
            button.wait_for_falling_edge().await;

            led.set_high();
            info!("Button Pressed");

            Timer::after_millis(100).await;
            button.wait_for_high().await;
            led.set_low();
        }
    };

    io_future.await;
}
