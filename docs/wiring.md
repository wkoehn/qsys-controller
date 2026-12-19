# Front panel wiring

Waveshare RP2350-POE-ETH with the 1.69-inch ST7789V2 LCD and the Bourns
PEC11R-4220F-S0024. The firmware runs the [LCD test](../README.md#lcd-bring-up)
at boot. The encoder pins are reserved. Wire lengths depend on the final CAD layout.

![Rear view of the controller pads and encoder terminals, LCD connections and encoder filter](wiring.svg)

## Orientation

Look at the [back of the controller](waveshare_rp2350_poe_eth/RP2350-POE-ETH_Pinout.webp)
with USB-C at the top and Ethernet at the bottom. Pad 1 is at the upper
right. Pads 1 through 16 run down the right edge. Pads 17 through 32 run
up the left edge. **Pad numbers and GP numbers are different.**

## LCD · eight wires

Use the labels on the display PCB. The [LCD schematic](waveshare_1.69inch_lcd/1.69inch_LCD_Module.pdf)
numbers connector P2 from BL (1) to VCC (8). Page 2 shows the silkscreen.
Check the supplied cable for continuity rather than relying on wire colors.

| LCD label | P2 pin | Controller pad | Connection | Function |
| --- | --- | --- | --- | --- |
| VCC | 8 | 28 | 3V3 OUT | Regulated 3.3 V, matching the logic level |
| GND | 7 | 13 | GND | Return next to the SPI clock |
| DIN | 6 | 15 | GP11 | SPI1 TX / MOSI, called SDA on the schematic |
| CLK | 5 | 14 | GP10 | SPI1 SCK, called SCL on the schematic |
| CS | 4 | 12 | GP9 | GPIO output, active low, idle high |
| DC | 3 | 11 | GP8 | GPIO output, low for commands, high for data |
| RST | 2 | 10 | GP7 | GPIO output, active low |
| BL | 1 | 9 | GP6 | Active-high backlight control, PWM slice 3 channel A |

The six signals and GND occupy pads 9 through 15. Route the VCC lead
separately to pad 28. Keep CLK near the ground lead. The display uses
transmit-only SPI1. There is no MISO connection. SPI0 remains dedicated to
the W6300 on GP16-GP21.

### Backlight

Connect **GP6 (pad 9) directly to BL (P2 pin 1)**. The module routes BL
through level shifter U1 and resistor R3 to transistor Q32, which switches
the backlight current. VCC supplies that current. The GP6 connection only
drives logic. No external LED driver or series resistor is needed here.

| GP6 output | Result |
| --- | --- |
| Low | Backlight off |
| High | Full brightness |
| Hardware PWM | Duty cycle sets the fraction of time the light is on |

The test uses Embassy's `Pwm::new_output_a` with `PWM_SLICE3` and `PIN_6`.
Hardware generates the pulses between updates. The default divider and
16-bit counter give about 2.3 kHz at a 150 MHz system clock.
The ST7789V2 display and sleep commands do not control this BL connection.

R2 pulls Q32's base toward the module rail, so the backlight may come on
before firmware takes control. Drive GP6 low early, initialize the panel,
draw the first frame, then enable the light. Verify reset behavior on the
bench before relying on a dark startup.

## Encoder · four wires

The [Bourns drawing](PEC11R_bourns_rotary_encoder.pdf) on page 2, bottom row,
shows the shaft side. With the two switch terminals above the three rotary
terminals, the lower row reads **A, C, B from the shaft side** and
**B, C, A from the solder side**. The two large side tabs are mechanical.

| Encoder terminal | Controller pad | Connection | Function |
| --- | --- | --- | --- |
| 1 | 17 | GP13 | Push switch, internal pull-up, low when pressed |
| A | 18 | GP14 via filter A | Quadrature A |
| B | 19 | GP15 via filter B | Quadrature B |
| C and 2 | 20 | GND | Join C to switch terminal 2 at the encoder |

The switch contacts are interchangeable. The jumper between C and one
switch terminal leaves a single ground return. No supply wire goes to the
bare encoder. If using a four-position connector, use the table order
(push, A, B, ground) and mark pin 1 at both ends.

### Input filter

Build two identical channels at the controller end. This follows the
filter topology on page 3 of the Bourns datasheet with **3.3 V** pull-ups
in place of the drawing's 5 V supply. Use the same 3V3 OUT rail as the LCD.

1. Pull the raw encoder contact up to 3.3 V with 10 kΩ.
2. Connect that contact through a second 10 kΩ resistor to the GPIO.
3. Connect 10 nF (0.01 µF) from the GPIO side of the series resistor to GND.

Total for A and B is four 10 kΩ resistors and two 10 nF capacitors. Disable
internal pulls on the two filtered inputs. For a temporary test without
the filter, connect A and B directly and enable their internal pull-ups.
Debounce the push switch separately.

## Before final assembly

- With USB and PoE disconnected, check each lead end to end. Confirm that
  pad 28 goes to LCD VCC and that neither VBUS nor VSYS is on the harness.
- Check the encoder with a meter before connecting it. Pressing the shaft
  should connect the push lead to ground. Rotating it should switch A and
  B independently against C.
- Bourns lists hand soldering as “not recommended” on page 1. For a
  permanent assembly, plan for a supported PCB termination and cable strain
  relief. Keep cable loads off the encoder contacts.
- Check the LCD pattern and backlight while Ethernet is running. Once
  encoder support is in place, test both directions and push. If the knob
  counts backwards, invert the direction in software.

See the [board resource map](waveshare_rp2350_poe_eth/README.md),
[display reference](waveshare_1.69inch_lcd/README.md) and
[current firmware pin assignments](../src/main.rs).
