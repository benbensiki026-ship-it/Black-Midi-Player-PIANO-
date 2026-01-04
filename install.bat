@echo off
REM Piano Application - Windows Installation Script
REM Note: Piano is primarily designed for Linux
REM This script will help set up WSL2 or indicate required tools

setlocal enabledelayedexpansion

title Piano Application - Installation Assistant

cls
echo.
echo ╔════════════════════════════════════════════════════════════╗
echo ║     Piano Application - Windows Installation Assistant    ║
echo ║                                                            ║
echo ║  WARNING: Piano is optimized for Linux.                  ║
echo ║  Recommended: Use Windows Subsystem for Linux 2 (WSL2)   ║
echo ╚════════════════════════════════════════════════════════════╝
echo.

echo.
echo What would you like to do?
echo.
echo 1) Install WSL2 and set up Piano on Linux
echo 2) View manual installation instructions
echo 3) Open Piano README
echo 4) Exit
echo.
set /p choice="Enter choice (1-4): "

if "%choice%"=="1" goto install_wsl2
if "%choice%"=="2" goto manual_install
if "%choice%"=="3" goto open_readme
if "%choice%"=="4" goto exit_script

echo Invalid choice. Please try again.
timeout /t 2
cls
goto :eof

:install_wsl2
cls
echo.
echo Installing WSL2...
echo.
echo This will:
echo   1. Enable Windows Subsystem for Linux
echo   2. Install WSL2 with Ubuntu
echo   3. Guide you through Piano installation
echo.
echo You may need to restart your computer.
echo.
pause

REM Enable WSL
powershell -Command "Enable-WindowsOptionalFeature -Online -FeatureName Microsoft-Windows-Subsystem-Linux -NoRestart" -ErrorAction SilentlyContinue

REM Enable Virtual Machine Platform
powershell -Command "Enable-WindowsOptionalFeature -Online -FeatureName VirtualMachinePlatform -NoRestart" -ErrorAction SilentlyContinue

echo.
echo Downloading WSL2 Linux Kernel...
echo Please wait...
echo.

REM Download WSL2 kernel (if not already present)
set "wsl_kernel=%TEMP%\wsl_update_x64.msi"

REM Alternative: Download from Microsoft
if not exist "%wsl_kernel%" (
    powershell -Command "Invoke-WebRequest -Uri 'https://wslstorestorage.blob.core.windows.net/wslblob/wsl_update_x64.msi' -OutFile '%wsl_kernel%'" 2>nul
    if exist "%wsl_kernel%" (
        echo Kernel downloaded. Installing...
        start /wait msiexec /i "%wsl_kernel%" /quiet /norestart
    )
)

echo.
echo Installing Ubuntu from Microsoft Store...
echo.
echo Please open Microsoft Store and search for "Ubuntu"
echo Install the latest Ubuntu (e.g., Ubuntu 22.04 LTS)
echo.
echo After installation, run these commands in Ubuntu:
echo   1. sudo apt-get update
echo   2. cd ~/piano
echo   3. chmod +x install.sh
echo   4. ./install.sh
echo.
pause

echo.
echo WSL2 setup complete!
echo.
echo Next steps:
echo   1. Restart your computer if prompted
echo   2. Open Microsoft Store and install Ubuntu
echo   3. Run the Piano install.sh script in Ubuntu
echo.
pause
goto :eof

:manual_install
cls
echo.
echo Manual Installation Instructions for Windows
echo.
echo Option A - Windows Subsystem for Linux 2 (Recommended)
echo ════════════════════════════════════════════════════════
echo 1. Open PowerShell as Administrator
echo 2. Run: wsl --install
echo 3. Install Ubuntu from Microsoft Store
echo 4. In Ubuntu terminal, run:
echo      cd ~/piano
echo      chmod +x install.sh
echo      ./install.sh
echo.
echo Option B - Native Windows (Advanced)
echo ════════════════════════════════════════════════════════
echo Piano requires Linux audio (ALSA) and GTK4.
echo You would need to:
echo   1. Install MSYS2 or MinGW
echo   2. Install GTK4 for Windows
echo   3. Replace ALSA with PortAudio
echo   4. Recompile the backend
echo.
echo This is NOT recommended for beginners.
echo.
echo Option C - Docker
echo ════════════════════════════════════════════════════════
echo 1. Install Docker Desktop
echo 2. Create Dockerfile with:
echo      FROM ubuntu:22.04
echo      RUN apt-get update && apt-get install build-essential...
echo      COPY piano /app/piano
echo      WORKDIR /app/piano
echo      RUN chmod +x install.sh && ./install.sh
echo 3. Run: docker run -it piano_image ./piano.sh
echo.
pause
goto :eof

:open_readme
cls
if exist "README.md" (
    start notepad README.md
) else (
    echo README.md not found!
    echo Please make sure you're in the Piano directory.
)
pause
goto :eof

:exit_script
exit /b 0
