#![no_std]
#![no_main]

mod display;
mod network;
#[cfg(feature = "qrc-test")]
mod qrc;
mod status;
mod ui;
mod usb;

use core::panic::PanicInfo;
use embassy_executor::Spawner;
use embassy_rp::{
    bind_interrupts, dma,
    gpio::{Input, Level, Output, Pull},
    peripherals, pio,
    pwm::Pwm,
    spi, trng,
};

bind_interrupts!(struct Irqs {
    PIO0_IRQ_0 => pio::InterruptHandler<peripherals::PIO0>;
    DMA_IRQ_0 => dma::InterruptHandler<peripherals::DMA_CH0>,
                 dma::InterruptHandler<peripherals::DMA_CH1>,
                 dma::InterruptHandler<peripherals::DMA_CH2>,
                 dma::InterruptHandler<peripherals::DMA_CH3>;
    USBCTRL_IRQ => embassy_rp::usb::InterruptHandler<peripherals::USB>;
    TRNG_IRQ => trng::InterruptHandler<peripherals::TRNG>;
});

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_rp::init(Default::default());
    usb::start(spawner, p.USB);
    defmt::info!("System boot");

    // Start dark. The LCD can initialize even with Ethernet disconnected.
    let backlight = Pwm::new_output_a(p.PWM_SLICE3, p.PIN_6, Default::default());
    let mut lcd_config = spi::Config::default();
    lcd_config.frequency = 8_000_000;
    let panel = display::Panel {
        reset: Output::new(p.PIN_7, Level::Low),
        dc: Output::new(p.PIN_8, Level::Low),
        cs: Output::new(p.PIN_9, Level::High),
        spi: spi::Spi::new_txonly(p.SPI1, p.PIN_10, p.PIN_11, p.DMA_CH3, Irqs, lcd_config),
    };
    spawner.spawn(display::run(panel, backlight).unwrap());

    // Onboard W6300 on SPI0.
    let cs = Output::new(p.PIN_17, Level::High);
    let reset = Output::new(p.PIN_20, Level::Low);
    let interrupt = Input::new(p.PIN_21, Pull::Up);
    let mut config = spi::Config::default();
    config.frequency = 16_000_000;
    let spi = spi::Spi::new(
        p.SPI0, p.PIN_18, p.PIN_19, p.PIN_16, p.DMA_CH1, p.DMA_CH2, Irqs, config,
    );
    let seed = trng::Trng::new(p.TRNG, Irqs, Default::default()).blocking_next_u64();
    let net = network::start(spawner, spi, cs, interrupt, reset, seed).await;

    spawner.spawn(status::led(p.PIO0, p.DMA_CH0, p.PIN_25, net).unwrap());
    match net {
        Ok(stack) => {
            spawner.spawn(network::log_changes(stack).unwrap());
            #[cfg(feature = "qrc-test")]
            spawner.spawn(qrc::probe(stack).unwrap());
        }
        Err(err) => defmt::error!("Network initialization failed: {}", err),
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
