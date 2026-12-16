//! USB CDC serial and the picotool reset interface share one USB device.
use embassy_executor::Spawner;
use embassy_rp::{Peri, peripherals::USB, usb::Driver};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, pipe::Pipe};
use embassy_usb::class::cdc_acm::{CdcAcmClass, State};
use static_cell::StaticCell;

use crate::Irqs;

type UsbDriver = Driver<'static, USB>;
type Serial = CdcAcmClass<'static, UsbDriver>;
const PACKET_SIZE: usize = 64;

static LOGS: Pipe<CriticalSectionRawMutex, 4096> = Pipe::new();

// defmt-serial writes synchronously inside a critical section. Stage one
// zero-terminated rzCOBS frame so a full pipe only drops whole messages.
#[derive(Default)]
struct LogWriter {
    frame: heapless::Vec<u8, 256>,
}

impl defmt_serial::EraseWrite for LogWriter {
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            let fits = self.frame.push(byte).is_ok();
            if byte != 0 {
                continue;
            }
            // An oversized frame stays full until its delimiter fails to fit.
            if fits && LOGS.free_capacity() >= self.frame.len() {
                // A write may stop at the end of the circular buffer.
                let mut remaining = self.frame.as_slice();
                while !remaining.is_empty() {
                    let Ok(n) = LOGS.try_write(remaining) else {
                        break;
                    };
                    remaining = &remaining[n..];
                }
            }
            self.frame.clear();
        }
    }

    // Only the async USB task can make progress on pending writes.
    fn flush(&mut self) {}
}

pub fn start(spawner: Spawner, usb: Peri<'static, USB>) {
    static CDC_STATE: StaticCell<State<'static>> = StaticCell::new();
    static WRITER: StaticCell<LogWriter> = StaticCell::new();
    defmt_serial::defmt_serial(WRITER.init(LogWriter::default()));

    let driver = Driver::new(usb, Irqs);
    let mut config = embassy_usb::Config::new(0x2e8a, 0x0009);
    config.device_release = 0x0011;
    let mut builder = rp_usb_reset::build_usb_builder!(driver, config);
    let serial = CdcAcmClass::new(
        &mut builder,
        CDC_STATE.init(State::new()),
        PACKET_SIZE as u16,
    );
    spawner.spawn(usb_task(builder.build()).unwrap());
    spawner.spawn(log_task(serial).unwrap());
}

#[embassy_executor::task]
async fn usb_task(mut device: embassy_usb::UsbDevice<'static, UsbDriver>) {
    device.run().await;
}

#[embassy_executor::task]
async fn log_task(serial: Serial) {
    let (mut tx, _rx, control) = serial.split_with_control();
    let mut packet = [0; PACKET_SIZE];
    loop {
        let n = LOGS.read(&mut packet).await;
        loop {
            tx.wait_connection().await;
            // defmt-print --dtr signals that the host has opened the port.
            while !control.dtr() {
                control.control_changed().await;
            }
            if tx.write_packet(&packet[..n]).await.is_ok() {
                break;
            }
        }
        // Terminate a full-size USB transfer even if the log goes quiet.
        if n == PACKET_SIZE {
            let _ = tx.write_packet(&[]).await;
        }
    }
}
