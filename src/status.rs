//! Onboard network status LED.
use embassy_rp::{
    Peri,
    peripherals::{DMA_CH0, PIN_25, PIO0},
    pio::Pio,
    pio_programs::ws2812::{PioWs2812, PioWs2812Program, Rgb},
};
use embassy_time::Timer;
use smart_leds::RGB8;

use crate::{
    Irqs,
    network::{self, Network, Status},
};

#[embassy_executor::task]
pub async fn led(
    pio: Peri<'static, PIO0>,
    dma: Peri<'static, DMA_CH0>,
    pin: Peri<'static, PIN_25>,
    net: Network,
) {
    let mut pio = Pio::new(pio, Irqs);
    let program = PioWs2812Program::new(&mut pio.common);
    // The onboard LED showed red for green with Embassy's default GRB order.
    let mut led = PioWs2812::<_, 0, 1, Rgb>::with_color_order(
        &mut pio.common,
        pio.sm0,
        dma,
        Irqs,
        pin,
        &program,
    );

    let mut blink = false;
    let mut previous = None;
    loop {
        blink = !blink;
        let color = match net.map(network::status) {
            Err(_) => RGB8::new(10, 0, 0),
            Ok(Status::LinkDown) => RGB8::new(10, 5, 0),
            Ok(Status::WaitingForDhcp) if blink => RGB8::new(0, 0, 10),
            Ok(Status::WaitingForDhcp) => RGB8::new(0, 0, 0),
            Ok(Status::Online(_)) => RGB8::new(0, 6, 0),
        };
        if previous != Some(color) {
            led.write(&[color]).await;
            previous = Some(color);
        }
        Timer::after_millis(300).await;
    }
}
