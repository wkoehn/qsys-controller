//! Read-only QRC bench test for Q-SYS Designer in Emulate mode.
use embassy_net::{Ipv4Address, Stack, tcp::TcpSocket};
use embassy_time::{Duration, Timer, with_timeout};
use embedded_io_async::Write;
use heapless::Vec;
use serde::Deserialize;

const STATUS: &[u8] = b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"StatusGet\",\"params\":0}\0";
const CONTROLS: &[u8] = b"{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"Control.Get\",\"params\":[\"CryRoomGain\",\"CryRoomMute\"]}\0";
const TIMEOUT: Duration = Duration::from_secs(5);
type Frame = Vec<u8, 2048>;

#[derive(defmt::Format, Debug)]
enum Error {
    Connect,
    Timeout,
    Disconnected,
    FrameTooLarge,
    InvalidReply,
    Remote(i32),
    CheckNamedControls,
    ExpectedEmulator,
}

#[derive(Deserialize)]
struct Header {
    id: Option<u32>,
    error: Option<RpcError>,
}

#[derive(Deserialize)]
struct RpcError {
    code: i32,
}

#[derive(Deserialize)]
struct Reply<T> {
    result: T,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Status<'a> {
    is_emulator: bool,
    design_name: &'a str,
    state: &'a str,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Control<'a> {
    name: &'a str,
    string: Option<&'a str>,
}

#[embassy_executor::task]
pub async fn probe(stack: Stack<'static>) {
    let Some(ip) = option_env!("QSYS_DESIGNER_IP").and_then(|s| s.parse::<Ipv4Address>().ok())
    else {
        defmt::error!("Set QSYS_DESIGNER_IP to the PC's IPv4 address and rebuild");
        return;
    };
    let mut rx = [0; 2048];
    let mut tx = [0; 512];
    loop {
        stack.wait_config_up().await;
        defmt::info!("QRC connecting to {}:1710", ip);
        let mut socket = TcpSocket::new(stack, &mut rx, &mut tx);
        let result = session(&mut socket, ip).await;
        socket.abort();
        let _ = with_timeout(Duration::from_secs(1), socket.flush()).await;
        if let Err(Error::ExpectedEmulator) = result {
            defmt::error!("QRC target is not an emulator. Stopping test");
            return;
        }
        if let Err(err) = result {
            defmt::warn!("QRC {}. Retrying in 5 s", err);
        }
        Timer::after_secs(5).await;
    }
}

async fn session(socket: &mut TcpSocket<'_>, ip: Ipv4Address) -> Result<(), Error> {
    with_timeout(TIMEOUT, socket.connect((ip, 1710)))
        .await
        .map_err(|_| Error::Timeout)?
        .map_err(|_| Error::Connect)?;
    let mut frame = Frame::new();
    request(socket, STATUS, 1, &mut frame).await?;
    let (reply, _) =
        serde_json_core::from_slice::<Reply<Status>>(&frame).map_err(|_| Error::InvalidReply)?;
    let status = reply.result;
    if !status.is_emulator {
        return Err(Error::ExpectedEmulator);
    }
    defmt::info!("QRC emulator {} ({})", status.design_name, status.state);

    // Only one request is outstanding, so the poll can reuse the same ID.
    let mut previous = Frame::new();
    loop {
        request(socket, CONTROLS, 2, &mut frame).await?;
        if frame != previous {
            log_controls(&frame)?;
            core::mem::swap(&mut previous, &mut frame);
        }
        Timer::after_millis(500).await;
    }
}

fn log_controls(frame: &[u8]) -> Result<(), Error> {
    let (reply, _) = serde_json_core::from_slice::<Reply<[Control; 2]>>(frame)
        .map_err(|_| Error::CheckNamedControls)?;
    let controls = reply.result;
    let find = |name| {
        controls
            .iter()
            .find(|c| c.name == name)
            .ok_or(Error::CheckNamedControls)
    };
    let gain = find("CryRoomGain")?;
    let mute = find("CryRoomMute")?;
    if let (Some(db), Some(state)) = (gain.string, mute.string) {
        defmt::info!("QRC CryRoomGain={} CryRoomMute={}", db, state);
    } else {
        // Some controls only return Value. Keep each USB log frame under 256 bytes.
        for chunk in frame.chunks(180) {
            defmt::info!("QRC {=[u8]:a}", chunk);
        }
    }
    Ok(())
}

async fn request(
    socket: &mut TcpSocket<'_>,
    bytes: &[u8],
    id: u32,
    frame: &mut Frame,
) -> Result<(), Error> {
    with_timeout(TIMEOUT, async {
        socket
            .write_all(bytes)
            .await
            .map_err(|_| Error::Disconnected)?;
        loop {
            frame.clear();
            // TCP may split a message or combine several. Leave bytes after NUL queued.
            loop {
                let complete = socket
                    .read_with(|data| append(frame, data))
                    .await
                    .map_err(|_| Error::Disconnected)??;
                if complete {
                    break;
                }
            }
            if frame.is_empty() {
                continue;
            }
            let (header, _) =
                serde_json_core::from_slice::<Header>(frame).map_err(|_| Error::InvalidReply)?;
            if header.id != Some(id) {
                continue; // Unsolicited EngineStatus or unrelated response.
            }
            if let Some(error) = header.error {
                return Err(Error::Remote(error.code));
            }
            return Ok(());
        }
    })
    .await
    .map_err(|_| Error::Timeout)?
}

fn append(frame: &mut Frame, data: &[u8]) -> (usize, Result<bool, Error>) {
    let end = data.iter().position(|&b| b == 0);
    let len = end.unwrap_or(data.len());
    if frame.extend_from_slice(&data[..len]).is_err() {
        return (0, Err(Error::FrameTooLarge));
    }
    (len + usize::from(end.is_some()), Ok(end.is_some()))
}
