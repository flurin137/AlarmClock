use embassy_futures::join::join4;
use embassy_rp::{
    gpio::{Input, Pin, Pull},
    Peri,
};
use embassy_sync::{blocking_mutex::raw::NoopRawMutex, pubsub::PubSubChannel};

#[derive(Debug, Clone)]
pub enum ButtonPress {
    Settings,
    Plus,
    Minus,
    Watch,
}

pub struct Buttons<'a> {
    button_1: Input<'a>,
    button_2: Input<'a>,
    button_3: Input<'a>,
    button_4: Input<'a>,
}

impl<'a> Buttons<'a> {
    pub fn new(
        pin_1: Peri<'a, impl Pin>,
        pin_2: Peri<'a, impl Pin>,
        pin_3: Peri<'a, impl Pin>,
        pin_4: Peri<'a, impl Pin>,
    ) -> Self {
        Self {
            button_1: Input::new(pin_1, Pull::Up),
            button_2: Input::new(pin_2, Pull::Up),
            button_3: Input::new(pin_3, Pull::Up),
            button_4: Input::new(pin_4, Pull::Up),
        }
    }

    pub async fn init(&mut self, channel: &PubSubChannel<NoopRawMutex, ButtonPress, 4, 4, 4>) {
        let pub1 = channel.publisher().unwrap();
        let pub2 = channel.publisher().unwrap();
        let pub3 = channel.publisher().unwrap();
        let pub4 = channel.publisher().unwrap();

        let button_1_future = async {
            self.button_1.wait_for_falling_edge().await;
            pub1.publish(ButtonPress::Watch).await;
            self.button_1.wait_for_high().await;
        };
        let button_2_future = async {
            self.button_2.wait_for_falling_edge().await;
            pub2.publish(ButtonPress::Watch).await;
            self.button_2.wait_for_high().await;
        };
        let button_3_future = async {
            self.button_3.wait_for_falling_edge().await;
            pub3.publish(ButtonPress::Watch).await;
            self.button_3.wait_for_high().await;
        };
        let button_4_future = async {
            self.button_4.wait_for_falling_edge().await;
            pub4.publish(ButtonPress::Watch).await;
            self.button_4.wait_for_high().await;
        };

        join4(
            button_1_future,
            button_2_future,
            button_3_future,
            button_4_future,
        )
        .await;
    }
}
