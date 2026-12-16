@echo off
setlocal
if not "%~1"=="" set "MONITOR_PORT=%~1"
if not defined MONITOR_PORT set "MONITOR_PORT=COM4"

set "ELF=%~dp0target\last-flashed.elf"
if not "%~2"=="" set "ELF=%~f2"
if not exist "%ELF%" (
    echo Missing firmware ELF. Run cargo run first or pass monitor.cmd COM4 path-to-elf. 1>&2
    exit /b 1
)

set "PATH=%~dp0target\tools\bin;%PATH%"
where.exe /q defmt-print.exe
if errorlevel 1 (
    echo Install the decoder with cargo install defmt-print --locked --version 1.2.0 --target x86_64-pc-windows-msvc --root target\tools 1>&2
    exit /b 1
)

rem Wait for the application to reappear after picotool resets the board.
powershell.exe -NoProfile -Command ^
  "$port = $env:MONITOR_PORT;" ^
  "if ($port -notmatch '^COM[0-9]+$') { [Console]::Error.WriteLine('Expected a port such as COM4.'); exit 1 }" ^
  "Write-Host ('Waiting for ' + $port + '...');" ^
  "for ($i = 0; $i -lt 60; $i++) {" ^
  "  if ([System.IO.Ports.SerialPort]::GetPortNames() -contains $port) { exit 0 }" ^
  "  Start-Sleep -Milliseconds 250" ^
  "}" ^
  "[Console]::Error.WriteLine('Timed out waiting for ' + $port + '. Check the USB cable and port number.'); exit 1"
if errorlevel 1 exit /b %errorlevel%

echo Listening on %MONITOR_PORT% with defmt-print. Press Ctrl+C to exit.
defmt-print.exe -e "%ELF%" serial --path "%MONITOR_PORT%" --baud 115200 --dtr
exit /b %errorlevel%
