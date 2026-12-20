# Q-SYS Designer communications test

Use a new bench design in **Emulate** mode. Both tests send only
`StatusGet` and `Control.Get` over TCP port 1710. They check
`IsEmulator` before reading controls. The LCD continues its simulated sweep.

## Check Designer from Windows

1. Create a blank design and press **F6** to emulate it.
2. From the project root run `.\qrc.cmd`. Look for `QRC emulator` followed
   by the design name and state. This first check needs no controls.
3. Press **F7** to return to Design mode. Add one **Gain** component
   and double-click it to open its control panel.
4. Drag the gain knob and mute button separately into **Named Controls**.
   Rename the entries exactly `CryRoomGain` and `CryRoomMute`, respectively.
5. Press **F6** again. Run `.\qrc.cmd -Watch`. Change gain, then toggle
   mute. Expect the initial values and one line for each observed change.
   Press **Ctrl+C** to stop. Use `.\qrc.cmd -Controls` for a single read.

The launcher uses Windows PowerShell with RemoteSigned for this process only.
It runs [Test-Qrc.ps1](../tools/Test-Qrc.ps1) against localhost by default.

## Check Designer from the RP2350

Use `ipconfig` to find the **PC's** LAN IPv4 address on the board's network.
Replace the example below with that address. Leave Designer emulating.

```powershell
$env:QSYS_DESIGNER_IP = '192.168.1.100'
cargo run --features qrc-test
```

Cargo embeds the address at build time, flashes the board and opens
`defmt-print`. After DHCP, look for `QRC emulator` and then a line like
`QRC CryRoomGain=-12.0dB CryRoomMute=Unmuted`. Move the knob and toggle
mute again. Both tests poll every 500 ms, so very brief changes can be missed.
Run plain `cargo run` to flash the demo without the QRC task.

- **Local connection refused** — check that Designer is in Emulate mode.
- **Local test works but the board times out** — check the PC address,
  LAN connectivity and whether Windows Firewall allows Designer to accept
  TCP 1710 from the board on the trusted bench network.
- **Emulator identified but control reads fail** — run `.\qrc.cmd -Controls`
  to see the reply or error. Check the two names and restart emulation.
  The board retries after five seconds following connection or read errors.

See the [QRC overview](https://help.qsys.com/Content/External_Control_APIs/QRC/QRC_Overview.htm)
and [command reference](https://help.qsys.com/Content/External_Control_APIs/QRC/QRC_Commands.htm)
for the NUL-terminated JSON-RPC messages.
