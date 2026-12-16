@echo off
picotool load -f -v -x "%~1" -t elf
rem picotool also returns negative errors, including -7 for no device.
if not "%errorlevel%"=="0" exit /b %errorlevel%

rem Keep the matching defmt table for standalone monitoring after later builds.
if not exist "%~dp0..\target" mkdir "%~dp0..\target"
copy /b /y "%~f1" "%~dp0..\target\last-flashed.elf" >nul
if errorlevel 1 exit /b 1
call "%~dp0..\monitor.cmd"
exit /b %errorlevel%
