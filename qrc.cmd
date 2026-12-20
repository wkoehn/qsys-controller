@echo off
powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File "%~dp0tools\Test-Qrc.ps1" %*
