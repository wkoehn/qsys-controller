#![no_std]
#![no_main]

use core::panic::PanicInfo;
use embassy_executor::Spawner;
use embassy_rp::pio_programs::ws2812::{PioWs2812, PioWs2812Program};
use embassy_rp::{bind_interrupts, dma, peripherals, pio, usb};
use embassy_time::Timer;
use embassy_usb::class::cdc_acm::{CdcAcmClass, State};
use smart_leds::RGB8;
use static_cell::StaticCell;

type PioHandler = pio::InterruptHandler<peripherals::PIO0>;
type DmaHandler = dma::InterruptHandler<peripherals::DMA_CH0>;
type UsbHandler = usb::InterruptHandler<peripherals::USB>;
type UsbDriver = usb::Driver<'static, peripherals::USB>;
type UsbDevice = embassy_usb::UsbDevice<'static, UsbDriver>;

static CDC_STATE: StaticCell<State<'static>> = StaticCell::new();

bind_interrupts!(struct Irqs {
    PIO0_IRQ_0 => PioHandler;
    DMA_IRQ_0 => DmaHandler;
    USBCTRL_IRQ => UsbHandler;
});

#[embassy_executor::task]
async fn usb_task(mut device: UsbDevice) {
    device.run().await;
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_rp::init(Default::default());

    let driver = usb::Driver::new(p.USB, Irqs);
    let mut config = embassy_usb::Config::new(0x2e8a, 0x0009);
    config.device_release = 0x0011;
    let mut builder = rp_usb_reset::build_usb_builder!(driver, config);
    let _serial = CdcAcmClass::new(&mut builder, CDC_STATE.init(State::new()), 64);
    let usb_device = builder.build();

    spawner.spawn(usb_task(usb_device).unwrap());

    let mut pio = pio::Pio::new(p.PIO0, Irqs);

    let program = PioWs2812Program::new(&mut pio.common);

    let mut led = PioWs2812::new(
        &mut pio.common,
        pio.sm0,
        p.DMA_CH0,
        Irqs,
        p.PIN_25,
        &program,
    );

    loop {
        led.write(&[RGB8::new(10, 10, 0)]).await;
        Timer::after_millis(200).await;
        led.write(&[RGB8::new(0, 0, 0)]).await;
        Timer::after_millis(200).await;
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
