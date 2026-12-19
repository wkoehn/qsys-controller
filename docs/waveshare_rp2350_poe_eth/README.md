# Waveshare RP2350-POE-ETH

This controller board uses an RP2350A, 16 MB of flash and a WIZnet W6300
Ethernet controller. Ethernet power requires the optional PoE module.
The USB-C port provides bench power, flashing and the firmware's USB serial log.

## Reference files

| Local copy | What to look up | Source |
| --- | --- | --- |
| [Offline guide](Waveshare_RP2350-POE-ETH.html) | Overview, resources, FAQ, examples and support | [Waveshare](https://docs.waveshare.com/RP2350-POE-ETH) |
| [Header pinout](RP2350-POE-ETH_Pinout.webp) | Physical pins, peripheral functions and SWD pads, viewed from the back | [Board overview](https://docs.waveshare.com/RP2350-POE-ETH#interface-introduction) |
| [GPIO assignments](RP2350-POE-ETH_GPIO.webp) | Which signals stay on the board | [Hardware resources](https://docs.waveshare.com/RP2350-POE-ETH/Resources-And-Documents#hardware) |
| [Schematic](RP2350-POE-ETH_Logic.pdf) | Ethernet, power, debug and onboard connections | [Waveshare PDF](https://files.waveshare.com/wiki/RP2350-POE-ETH/RP2350-POE-ETH_Logic.pdf) |
| [Dimensioned drawing](RP2350-POE-ETH_Dimensions.webp) | Board outline, pad spacing and RJ45 overhang | [Dimensions](https://docs.waveshare.com/RP2350-POE-ETH#dimensions) |
| [RP2350 datasheet](RP2350_Datasheet.pdf) | GPIO functions, SPI, PIO, DMA and USB | [Raspberry Pi via Waveshare](https://files.waveshare.com/wiki/common/Rp2350-datasheet.pdf) |
| [Hardware design with RP2350](Hardware_Design_with_RP2350.pdf) | Power, clock, flash and PCB layout for a custom board | [Raspberry Pi via Waveshare](https://files.waveshare.com/wiki/common/Hardware-design-with-rp2350.pdf) |
| [W6300 datasheet v1.0.2](W6300_DS_V102E.pdf) | Ethernet controller registers, SPI transactions and interrupts | [WIZnet](https://docs.wiznet.io/Product/Chip/Ethernet/W6300/datasheet) |
| [XL-0807RGBC-WS2812B datasheet](XL-0807RGBC-WS2812B.pdf) | Onboard RGB LED timing and electrical characteristics | [Waveshare PDF](https://files.waveshare.com/wiki/common/XL-0807RGBC-WS2812B.pdf) |

Saved 2026-12-19. Open the HTML guide in a browser. It includes the board's
seven documentation pages and embedded illustrations. Keep the files together
for local links. [Example source code](https://github.com/waveshareteam/RP2350-POE-ETH),
software downloads and other external references still require a connection.

## Wiring the wall controller

Use GP numbers in firmware. The physical pin numbers in the [rear view](RP2350-POE-ETH_Pinout.webp)
refer to the two 16-pin header rows. For example, physical pin 16 is GP12.
GP16 is wired internally to the Ethernet controller.

| RP2350 GPIO | Physical pin | Signal | Project use |
| --- | --- | --- | --- |
| GP0–GP3 | 1, 2, 4, 5 | GPIO | Available |
| GP4-GP5 | 6, 7 | GPIO | Available |
| GP6 | 9 | PWM3 A | LCD backlight |
| GP7 | 10 | GPIO | LCD reset |
| GP8 | 11 | GPIO | LCD data/command |
| GP9 | 12 | GPIO | LCD chip select |
| GP10 | 14 | SPI1 SCK | LCD clock |
| GP11 | 15 | SPI1 TX | LCD data |
| GP12 | 16 | GPIO | Available |
| GP13 | 17 | GPIO | Encoder push (planned) |
| GP14 | 18 | GPIO | Encoder A (planned) |
| GP15 | 19 | GPIO | Encoder B (planned) |
| GP16 | Internal | SPI0 RX / MISO | W6300 data to RP2350 |
| GP17 | Internal | SPI0 CSn | W6300 software-controlled chip select |
| GP18 | Internal | SPI0 SCK | Ethernet clock |
| GP19 | Internal | SPI0 TX / MOSI | RP2350 data to W6300 |
| GP20 | Internal | RSTn | W6300 reset |
| GP21 | Internal | INTn | W6300 interrupt |
| GP22 | 21 | GPIO | Available |
| GP23 | Internal | POE_DET | PoE detection |
| GP24 | Internal | USB_DET | USB power detection |
| GP25 | Internal | WS2812_DI | Network status LED |
| GP26–GP28 | 23, 24, 26 | ADC0–ADC2 or GPIO | Available |
| GP29 | Internal | ADC3 | No header pin |

The [firmware setup](../../src/main.rs) configures SPI0 at 16 MHz with DMA
channels 1 and 2. The [status LED](../../src/status.rs) uses PIO0 state
machine 0, DMA channel 0 and RGB byte order. The [front panel wiring plan](../wiring.md)
uses GP10/GP11 for SPI1 so the encoder can use GP14/GP15 as consecutive inputs.
The [LCD test](../../src/display.rs) uses DMA channel 3 and PWM3 A.

## Mechanical fit

[RP2350-POE-ETH-Kit.step](RP2350-POE-ETH-Kit.step) is a project-built layout
model for enclosure planning and wire routing. The main board and installed
PoE Module B are separate subassemblies. The GPIO rows are bare for soldering.
The model excludes cables, mating plugs and wire solder joints.

| Feature | Dimensions in mm | Basis |
| --- | --- | --- |
| Main PCB | 21 wide × 63 long | [Waveshare drawing](RP2350-POE-ETH_Dimensions.webp) |
| GPIO centers | 17.78 between rows, 2.54 pitch, first pair 1.35 from USB end | Drawing |
| RJ45 face | 65.88 from USB-side PCB edge, 2.88 beyond opposite edge | Drawing |
| PoE board | 21 × 35.5, with 11 between facing PCB surfaces | Estimated from [kit photos](https://www.waveshare.com/rp2350-poe-eth.htm) and connector geometry |
| Overall model | 21 wide × 67.38 long × 18.39 high | CAD bounds including estimated 1.5 USB-C overhang and underside parts |

The origin is the midpoint of the USB-side PCB edge on the component face.
With USB at the top and the jack at the bottom, +X points right, −Y points
toward the jack and +Z points toward the PoE board. Pin 1 is at
(-8.89, -1.35, 0). Use the hole centers for wire endpoints.

Verify the assembled height, fastener positions, hole diameters and port
clearances on the hardware before cutting the enclosure. Both PCB thicknesses
are assumed to be 1.6 mm. Component shapes and positions are approximate.
Leave room for the Ethernet plug, latch and cable bend.

![Layout model with the PoE module installed](RP2350-POE-ETH-Kit.png)
