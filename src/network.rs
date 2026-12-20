//! W6300 in MACRAW mode. Embassy owns DHCP and the TCP/IP stack.
use embassy_executor::Spawner;
use embassy_futures::select::select;
use embassy_net::{Config, Ipv4Cidr, Stack, StackResources};
use embassy_net_wiznet::{self as wiznet, chip::W6300};
use embassy_rp::{
    gpio::{Input, Output},
    otp,
    peripherals::SPI0,
    spi::{Async, Spi},
};
use embassy_time::Delay;
use embedded_hal_bus::spi::ExclusiveDevice;
use static_cell::StaticCell;

type Bus = Spi<'static, SPI0, Async>;
type Device = ExclusiveDevice<Bus, Output<'static>, Delay>;
type Driver = wiznet::Runner<'static, W6300, Device, Input<'static>, Output<'static>>;

#[derive(Clone, Copy, Debug)]
pub enum Error {
    ChipId,
    Spi,
    WrongVersion { expected: u8, actual: u8 },
}

impl defmt::Format for Error {
    fn format(&self, f: defmt::Formatter) {
        match self {
            Self::ChipId => defmt::write!(f, "RP2350 chip ID read failed"),
            Self::Spi => defmt::write!(f, "W6300 SPI error"),
            Self::WrongVersion { expected, actual } => {
                defmt::write!(
                    f,
                    "W6300 expected ID {:#04x}, read {:#04x}",
                    expected,
                    actual
                )
            }
        }
    }
}

pub type Network = Result<Stack<'static>, Error>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Status {
    LinkDown,
    WaitingForDhcp,
    Online(Ipv4Cidr),
}

pub fn status(stack: Stack<'_>) -> Status {
    if !stack.is_link_up() {
        Status::LinkDown
    } else if let Some(config) = stack.config_v4() {
        Status::Online(config.address)
    } else {
        Status::WaitingForDhcp
    }
}

// Network events must be recorded even when no terminal is connected.
#[embassy_executor::task]
pub async fn log_changes(stack: Stack<'static>) {
    loop {
        match status(stack) {
            Status::LinkDown => {
                defmt::info!("Ethernet link down");
                stack.wait_link_up().await;
            }
            Status::WaitingForDhcp => {
                defmt::info!("Ethernet link up, waiting for DHCP");
                select(stack.wait_config_up(), stack.wait_link_down()).await;
            }
            Status::Online(ip) => {
                defmt::info!("DHCP {}", ip);
                stack.wait_config_down().await;
            }
        }
    }
}

pub async fn start(
    spawner: Spawner,
    spi: Bus,
    cs: Output<'static>,
    interrupt: Input<'static>,
    reset: Output<'static>,
    seed: u64,
) -> Network {
    static BUFFERS: StaticCell<wiznet::State<4, 4>> = StaticCell::new();
    // One socket for DHCP, one for the optional Q-SYS TCP connection.
    static RESOURCES: StaticCell<StackResources<2>> = StaticCell::new();

    // Stable, locally administered unicast MAC from the RP2350's factory ID.
    let id = otp::get_chipid().map_err(|_| Error::ChipId)?.to_be_bytes();
    let mac = [(id[2] & 0xfc) | 0x02, id[3], id[4], id[5], id[6], id[7]];
    let device = ExclusiveDevice::new(spi, cs, Delay).unwrap();
    let (ethernet, driver) = wiznet::new::<_, _, W6300, _, _, _>(
        mac,
        BUFFERS.init_with(wiznet::State::new),
        device,
        interrupt,
        reset,
    )
    .await
    .map_err(|err| match err {
        wiznet::InitError::SpiError(_) => Error::Spi,
        wiznet::InitError::InvalidChipVersion { expected, actual } => {
            Error::WrongVersion { expected, actual }
        }
    })?;

    let mut dhcp = embassy_net::DhcpConfig::default();
    dhcp.hostname = Some("qsys-controller".try_into().unwrap());
    let (stack, runner) = embassy_net::new(
        ethernet,
        Config::dhcpv4(dhcp),
        RESOURCES.init_with(StackResources::new),
        seed,
    );
    defmt::info!("W6300 initialized, MAC {}", stack.hardware_address());
    spawner.spawn(ethernet_task(driver).unwrap());
    spawner.spawn(stack_task(runner).unwrap());
    Ok(stack)
}

#[embassy_executor::task]
async fn ethernet_task(driver: Driver) {
    driver.run().await
}

#[embassy_executor::task]
async fn stack_task(mut runner: embassy_net::Runner<'static, wiznet::Device<'static>>) {
    runner.run().await
}
