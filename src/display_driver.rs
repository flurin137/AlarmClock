use embedded_hal::digital::OutputPin;
use max7219::{connectors::PinConnector, MAX7219};

pub struct Display<DATA, CS, SCK>
where
    DATA: OutputPin,
    CS: OutputPin,
    SCK: OutputPin,
{
    display: MAX7219<PinConnector<DATA, CS, SCK>>,
}

impl<DATA, CS, SCK> Display<DATA, CS, SCK>
where
    DATA: OutputPin,
    CS: OutputPin,
    SCK: OutputPin,
{
    pub fn create(display_count: usize, data_out: DATA, cs: CS, sck: SCK) -> Self {
        let mut display = MAX7219::from_pins(display_count, data_out, cs, sck).unwrap();

        // make sure to wake the display up
        display.power_on().unwrap();
        display.set_intensity(0, 0x1).unwrap();

        Self { display }
    }

    pub fn display_time(&mut self) {
        let time = b"  1338  ";
        _ = self.display.write_str(0, time, 0b00010000);
    }

    pub fn display_text(&mut self, text: &[u8; 8]) {
        _ = self.display.write_str(0, text, 0);
    }
}
