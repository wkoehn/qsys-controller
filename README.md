# Q-SYS wall controller

Rust and Embassy firmware for the [Waveshare RP2350-POE-ETH](https://docs.waveshare.com/RP2350-POE-ETH).
The first network milestone is a DHCPv4 lease and a successful ping.
The optional [Q-SYS Designer bench test](docs/qrc.md) reads gain and mute
from an emulated design and logs changes over USB. The LCD still runs its demo.

See the [display and encoder wiring plan](docs/wiring.md) for physical pad
numbers, connector orientation and the encoder filter. The LCD test runs
at boot. The encoder pins are still reserved.

## LCD bring-up

With power disconnected, check the [eight LCD leads](docs/wiring.md#lcd--eight-wires),
especially VCC on pad 28 (3V3 OUT) and GND on pad 13. Connect USB and run
`cargo run`. The test works with Ethernet unplugged.

The simulated volume rises from 0% to 100% with sound on, then falls
to 0% while muted. It repeats without reading the encoder or sending any
audio commands. Backlight duty stays at 70% so changes in brightness are
easy to spot. See `STEADY_BRIGHTNESS` and `TARGET_FPS` in
[display.rs](src/display.rs).

![Cry room volume demo at the target cadence](docs/cry-room.gif)

Each sweep targets 100 one-point updates in four seconds. The USB log
reports the elapsed time and average update rate after each sweep. This
includes rendering, transfer and pacing, excluding the pauses and full
redraws at the ends. Compare `cargo run` with `cargo run --release` if
the rate falls below 25 fps. SPI1 is write-only, so verify the image on
the LCD as well. If the backlight is on but the image is missing, check
CLK, DIN, CS, DC and RST.

## Bench test on Windows

Install picotool and the [serial decoder](#serial-monitor-on-windows) first.

1. Power the board over USB-C and leave Ethernet unplugged. From the project
   directory, run `cargo run` (or `cargo run --release`). The runner uses picotool
   to flash, verify and restart the board. Use BOOTSEL for the first flash
   if the current firmware lacks the USB reset interface.
2. `defmt-print` opens in the same terminal. The LED should turn amber. Look for
   `System boot`, the W6300 MAC address and `Ethernet link down`. The log
   also reports the LCD demo and its update rate throughout the test.
3. Connect Ethernet to a network with DHCP. The LED blinks blue while waiting
   for a lease, then turns green. A quick lease may skip the visible blink.
   The DHCP hostname is `qsys-controller`.
4. From a computer on the same LAN, ping the IPv4 address printed over USB.
   For example, if the report ends in `DHCP 192.168.1.42/24`, run
   `ping 192.168.1.42`. A green LED confirms an address, not Core connectivity.
5. Keep USB power connected. Unplug Ethernet, wait for amber, then reconnect.
   Verify the address and repeat the ping. The MAC should survive a reboot.

A solid red LED indicates an initialization error. Read the serial message
for a chip ID, SPI, or W6300 version error. If the LED stays blue, check
DHCP availability on the switch port's VLAN.

## Serial monitor on Windows

The RP2350 sends binary `defmt` frames over USB CDC. Install the Windows
decoder from the project root once and again after `cargo clean` if you use
the project-local installation. A copy on PATH works too.

```powershell
cargo install defmt-print --locked --version 1.2.0 --target x86_64-pc-windows-msvc --root target\tools
```

Close any other monitor holding the port. After a successful `cargo run` or
`cargo run --release`, the runner saves the matching firmware ELF in
`target\last-flashed.elf`, waits up to 15 seconds for COM4 and starts
`defmt-print` at 115200 with DTR enabled. Press Ctrl+C to exit.

To use a different port, set `$env:MONITOR_PORT = 'COM5'` in PowerShell
before running Cargo. Use `.\monitor.cmd` to reopen the decoder without
flashing, or `.\monitor.cmd COM5` for a one-time port override. For a manual
flash, pass the matching ELF as the second argument. The decoder needs the
exact build that produced the frames.

### Reading the event log

Timestamps show RP2350 uptime in seconds with millisecond precision.
The USB task waits for DTR before sending queued events. Ethernet and the
LED run independently. The queue holds 4 KiB. New frames that exceed 256
encoded bytes or the available queue space are dropped whole. Reopening
the monitor only shows unsent and new messages.

The first link reading is Embassy's initial state before the first PHY check.
The W6300 driver checks link status every 500 ms, so a shorter dropout may
go undetected.

To test delayed startup, close the monitor, reset the board with Ethernet connected,
wait for the LED to turn green, then run `.\monitor.cmd`. Check that the log
starts with `System boot` and includes the DHCP address. Use `defmt::info!`,
`defmt::warn!` or `defmt::error!` after USB initialization. The default
`DEFMT_LOG` filter includes application info and dependency warnings. Set
`$env:DEFMT_LOG = 'warn,qsys_controller=info,embassy_net=debug'` before
building to include network stack debug messages.

### Recover a missing USB connection

If picotool reports no accessible device and the board's serial port is
missing, hold BOOT, tap RESET, then release BOOT. When the RP2350 drive
appears, run `cargo run --release`. The serial port returns after the
firmware starts. It is normally absent in BOOTSEL mode.

If the drive appears but picotool still cannot access the board, build a
USB recovery image from the project directory in PowerShell.

```powershell
cargo build --release --locked
$elf = 'target\thumbv8m.main-none-eabihf\release\qsys-controller'
picotool uf2 convert $elf -t elf "$elf.uf2" --platform rp2350
```

Copy the resulting `qsys-controller.uf2` onto the RP2350 drive. After the
board restarts, run `.\monitor.cmd COM4 $elf` to decode that build's messages.

## Firmware layout

- `src/main.rs` assigns pins, DMA channels and interrupts and starts the tasks.
- `src/network.rs` drives the W6300 in MACRAW mode. Embassy runs the IP stack
  and DHCP. One socket slot is reserved for the Q-SYS TCP client.
- `src/qrc.rs` runs the read-only Designer test with the `qrc-test` feature.
- `src/usb.rs` queues `defmt` frames, sends them over CDC serial and preserves the
  picotool reset interface.
- `src/status.rs` shows network state on the onboard WS2812.
- `src/ui.rs` renders the volume dial, room name and speaker status with
  `embedded-graphics` and the [Poppins font](docs/OFL-Poppins.txt) from
  `incised-text`. The static RGB565 framebuffer holds 134,400 bytes.
- `src/display.rs` initializes the ST7789V2 and drives the demo over SPI1
  using DMA. At each change of mute state it sends the whole frame.
  Each one-point step updates only the 120 × 56 readout and a 36 × 36
  window around the moving end of the dial.

| Peripheral | GPIO | Resources |
| --- | --- | --- |
| W6300 | 16 MISO, 17 CS, 18 SCK, 19 MOSI, 20 reset, 21 interrupt | SPI0, DMA 1 and 2 |
| WS2812 | 25 | PIO0 SM0, DMA 0 |
| LCD | 6 BL, 7 RST, 8 DC, 9 CS, 10 CLK, 11 DIN | SPI1, DMA 3, PWM3 A |

The [wiring plan](docs/wiring.md) reserves GP13-GP15 for the encoder.
The firmware derives a locally administered
MAC from the RP2350 chip ID and uses a fresh hardware random seed for the
network stack at boot.

## Build without flashing

Install the Rust target with `rustup target add thumbv8m.main-none-eabihf`.
Run `cargo build --release --locked` to build without touching the board.
