#![no_std]
#![no_main]
#![allow(stable_features, unknown_lints, async_fn_in_trait)]

use defmt::info;
use embassy_executor::Spawner;
use embassy_rp::gpio::{Input, Level, Output, Pull};
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let peripherals = embassy_rp::init(Default::default());

    Timer::after_millis(10).await;

    let button_pin = peripherals.PIN_13;
    let led_pin = peripherals.PIN_9;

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
