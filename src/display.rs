//! Waveshare 1.69-inch ST7789V2 panel and backlight.
use crate::ui::{self, Frame};
use embassy_rp::{
    gpio::Output,
    peripherals::SPI1,
    pwm::{Pwm, SetDutyCycle},
    spi::{self, Async, Spi},
};
use embassy_time::{Duration, Instant, Timer};
use embedded_graphics::{prelude::Dimensions, primitives::Rectangle};
use static_cell::ConstStaticCell;

const STEADY_BRIGHTNESS: u8 = 70;
const TARGET_FPS: u64 = 25;

// Panel settings from Waveshare's LCD_1in69.c, portrait orientation.
const INIT: &[(u8, &[u8])] = &[
    (0x36, &[0x00]),                         // RGB, no rotation
    (0x3a, &[0x05]),                         // 16-bit RGB565
    (0xb2, &[0x0b, 0x0b, 0x00, 0x33, 0x35]), // porch timing
    (0xb7, &[0x11]),                         // gate voltage
    (0xbb, &[0x35]),                         // VCOM
    (0xc0, &[0x2c]),
    (0xc2, &[0x01]),
    (0xc3, &[0x0d]),
    (0xc4, &[0x20]),
    (0xc6, &[0x13]), // frame rate
    (0xd0, &[0xa4, 0xa1]),
    (0xd6, &[0xa1]),
    // Positive and negative gamma curves.
    (
        0xe0,
        &[
            0xf0, 0x06, 0x0b, 0x0a, 0x09, 0x26, 0x29, 0x33, 0x41, 0x18, 0x16, 0x15, 0x29, 0x2d,
        ],
    ),
    (
        0xe1,
        &[
            0xf0, 0x04, 0x08, 0x08, 0x07, 0x03, 0x28, 0x32, 0x40, 0x3b, 0x19, 0x18, 0x2a, 0x2e,
        ],
    ),
    (0xe4, &[0x25, 0x00, 0x00]),
    (0x21, &[]), // inversion on for this IPS panel
    (0x11, &[]), // exit sleep
];

pub struct Panel {
    pub reset: Output<'static>,
    pub dc: Output<'static>,
    pub cs: Output<'static>,
    pub spi: Spi<'static, SPI1, Async>,
}

impl Panel {
    // Short register writes finish before DC changes. Only pixel data uses DMA.
    fn command(&mut self, cmd: u8, data: &[u8]) -> Result<(), spi::Error> {
        self.dc.set_low();
        self.spi.blocking_write(&[cmd])?;
        self.dc.set_high();
        self.spi.blocking_write(data)
    }

    async fn init(&mut self) -> Result<(), spi::Error> {
        // RESET starts low and the PWM duty starts at zero.
        Timer::after_millis(100).await;
        self.reset.set_high();
        Timer::after_millis(150).await;

        self.cs.set_low();
        for &(cmd, data) in INIT {
            self.command(cmd, data)?;
        }
        Timer::after_millis(120).await;
        let result = self.command(0x29, &[]); // display on
        self.cs.set_high();
        result
    }

    // ST7789 windows use inclusive endpoints and a 20-row vertical offset.
    fn window(&mut self, area: Rectangle) -> Result<(), spi::Error> {
        let first = area.top_left;
        let last = area.bottom_right().unwrap();
        let range = |a: i32, b: i32| {
            let [a1, a2] = (a as u16).to_be_bytes();
            let [b1, b2] = (b as u16).to_be_bytes();
            [a1, a2, b1, b2]
        };
        self.command(0x2a, &range(first.x, last.x))?;
        self.command(0x2b, &range(first.y + 20, last.y + 20))?;
        self.command(0x2c, &[])
    }

    async fn flush(&mut self, frame: &Frame, area: Rectangle) -> Result<(), spi::Error> {
        self.cs.set_low();
        let result = self.write_area(frame, area).await;
        self.cs.set_high();
        result
    }

    async fn write_area(&mut self, frame: &Frame, area: Rectangle) -> Result<(), spi::Error> {
        self.window(area)?;
        if area == frame.bounding_box() {
            return self.spi.write(frame.data()).await;
        }
        // Keep CS asserted across rows so the panel advances the address.
        for y in area.rows() {
            let start = (y as usize * ui::WIDTH + area.top_left.x as usize) * 2;
            let end = start + area.size.width as usize * 2;
            self.spi.write(&frame.data()[start..end]).await?;
        }
        Ok(())
    }
}

// Bench demo only. No encoder input or Q-SYS commands.
async fn demo(
    panel: &mut Panel,
    backlight: &mut Pwm<'_>,
    frame: &mut Frame,
) -> Result<(), spi::Error> {
    panel.init().await?;
    for muted in [false, true].into_iter().cycle() {
        let start = if muted { 100 } else { 0 };
        ui::draw(frame, start, muted);
        panel.flush(frame, frame.bounding_box()).await?;
        backlight.set_duty_cycle_percent(STEADY_BRIGHTNESS).unwrap();
        Timer::after_millis(250).await;

        let sweep = Instant::now();
        for step in 1..=100 {
            // Include rendering and SPI time in the frame budget.
            let next = Instant::now() + Duration::from_micros(1_000_000 / TARGET_FPS);
            let level = if muted { 100 - step } else { step };
            let patch = ui::step(frame, level, muted);
            panel.flush(frame, patch).await?;
            panel.flush(frame, ui::READOUT).await?;
            Timer::at(next).await;
        }
        let ms = sweep.elapsed().as_millis();
        let tenths = (1_000_000 + ms / 2) / ms;
        defmt::info!(
            "LCD 100 updates in {} ms ({}.{} fps), muted={}",
            ms,
            tenths / 10,
            tenths % 10,
            muted
        );
        Timer::after_millis(250).await;
    }
    Ok(())
}

#[embassy_executor::task]
pub async fn run(mut panel: Panel, mut backlight: Pwm<'static>) {
    static FRAME: ConstStaticCell<Frame> = ConstStaticCell::new(Frame::new());
    defmt::info!(
        "LCD volume demo, target {} fps, backlight {}%",
        TARGET_FPS,
        STEADY_BRIGHTNESS
    );
    if demo(&mut panel, &mut backlight, FRAME.take())
        .await
        .is_err()
    {
        panel.cs.set_high();
        defmt::error!("LCD SPI transfer failed");
    }
}
