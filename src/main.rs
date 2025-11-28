#![no_std]
#![no_main]
#![allow(stable_features, unknown_lints, async_fn_in_trait)]

mod buttons;
mod display_driver;

use crate::buttons::Buttons;
use crate::display_driver::Display;
use defmt::info;
use embassy_executor::Spawner;
use embassy_rp::gpio::{Input, Level, Output, Pull};
use embassy_rp::spi;
use embassy_sync::pubsub::PubSubChannel;
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let peripherals = embassy_rp::init(Default::default());

    Timer::after_millis(10).await;

    let button_pin = peripherals.PIN_13;
    let led_pin = peripherals.PIN_14;

    let mut config = spi::Config::default();
    config.frequency = 10_000_000;

    let display_count = 4;
    let data_out = Output::new(peripherals.PIN_11, Level::Low);
    let cs = Output::new(peripherals.PIN_9, Level::Low);
    let sck = Output::new(peripherals.PIN_10, Level::Low);

    let mut buttons = Buttons::new(
        peripherals.PIN_18,
        peripherals.PIN_19,
        peripherals.PIN_20,
        peripherals.PIN_21,
    );

    let mut display = Display::create(display_count, data_out, cs, sck);

    let button_presses_channel = PubSubChannel::new();

    display.display_time();
    buttons.init(&button_presses_channel).await;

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
