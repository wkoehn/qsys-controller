# Waveshare 1.69-inch LCD module

The 240 × 280 IPS panel uses an ST7789V2 controller over four-wire SPI.
The board measures 31.5 × 39.0 mm. Use the dimensioned drawing for enclosure work.

## Reference files

| Local copy | What to look up | Waveshare source |
| --- | --- | --- |
| [Offline wiki](Waveshare_1.69inch_LCD_Wiki.html) | Wiring diagrams, interface timing, demos and FAQ | [Live wiki](https://www.waveshare.com/wiki/1.69inch_LCD_Module) |
| [Module schematic](1.69inch_LCD_Module.pdf) | Connector, level shifting, power and backlight | [PDF](https://files.waveshare.com/upload/2/2b/1.69inch_LCD_Module.pdf) |
| [ST7789V2 datasheet](ST7789V2.pdf) | Commands, address windows and pixel formats | [PDF](https://files.waveshare.com/upload/c/c9/ST7789V2.pdf) |
| [Dimensioned drawing](1.69inch_LCD_Module_2Ddrawing.pdf) | Mounting holes, outline and display position | [PDF](https://files.waveshare.com/upload/4/41/1.69inch_LCD_Module_2Ddrawing.pdf) |
| [STEP model](1_69inch-lcd-module.stp) | Import into Onshape to check fit | [STEP](https://files.waveshare.com/wiki/1.69inch%20LCD%20Module/1_69inch-lcd-module.stp) |

Saved 2026-12-19 from [wiki revision 88741](https://www.waveshare.com/w/index.php?title=1.69inch_LCD_Module&oldid=88741).
Open the HTML file in a browser. The images are embedded. Demo archives and external sites still require a connection.

## RP2350 wiring reference

Follow the [front panel wiring plan](../wiring.md) for the RP2350-POE-ETH.
Use 3.3 V for both supply and logic. The wiki's Raspberry Pi header numbers
refer to a Linux board. The table below follows the **module** connector P2
from VCC to BL, in descending schematic pin order.

| P2 | Module label | Controller | Header pad |
| --- | --- | --- | --- |
| 8 | VCC | 3V3 OUT | 28 |
| 7 | GND | GND | 13 |
| 6 | DIN | GP11 / SPI1 TX | 15 |
| 5 | CLK | GP10 / SPI1 SCK | 14 |
| 4 | CS | GP9 | 12 |
| 3 | DC | GP8 | 11 |
| 2 | RST | GP7 | 10 |
| 1 | BL | GP6 / PWM3 A | 9 |

The [backlight notes](../wiring.md#backlight) cover the onboard transistor,
GPIO on/off control, PWM dimming and power-up behavior.

The controller has 240 × 320 pixels of addressable memory. The panel exposes
240 × 280 pixels. Check the address window and offset for each orientation
when bringing up the display. Waveshare's example uses RGB565.
