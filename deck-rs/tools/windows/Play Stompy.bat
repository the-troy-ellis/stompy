@echo off
rem Starts Stompy, getting the newest build first (launcher\stompy-launch.ps1, docs/testers.md).
rem Keep this file short and the same: Windows reads a running .bat as it goes, so the launcher
rem never replaces it.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0launcher\stompy-launch.ps1" %*
if errorlevel 1 pause
