# EluMonitor

A system monitor for Linux and Windows built with Rust, GTK4, and libadwaita.

EluMonitor presents live CPU, memory, NVIDIA GPU, network, storage, and temperature data in a compact dashboard, with a separate view for the busiest processes.

## Features

- Live CPU and per-thread utilization, frequency, and load average
- Memory and swap usage with rolling history graphs
- NVIDIA GPU utilization, VRAM, temperature, power, and fan speed through NVML
- Network throughput and cumulative transfer totals
- Mounted filesystem usage and available hardware temperature sensors
- Processes sorted by CPU use, with memory and PID details
- Native GTK4/libadwaita interface and dark/light theme support

## Downloads

Download the current binaries from [GitHub Releases](https://github.com/Eluzaridze/EluMonitor/releases):

- **Linux (x86_64):** `EluMonitor-x86_64.AppImage` — make executable and run (`chmod +x EluMonitor-x86_64.AppImage && ./EluMonitor-x86_64.AppImage`).
- **Windows (x86_64):** `EluMonitor-windows-x86_64.zip` — extract the entire archive and launch `EluMonitor.bat`.

NVIDIA GPU data is available when the NVIDIA driver with NVML is installed. Other metrics work without NVIDIA hardware. Hardware temperature sensors depend on OS and hardware support.

## Build from source on Linux

On Arch Linux, install the build dependencies:

```sh
sudo pacman -S --needed rust gtk4 libadwaita pkgconf
git clone https://github.com/Eluzaridze/EluMonitor.git
cd EluMonitor
cargo build --release --locked
./target/release/elumonitor
```

On other Linux distributions, install Rust, the GTK4 and libadwaita development packages, and `pkg-config`, then run the same `cargo build --release --locked` command.

## Install for the current user

```sh
./install.sh
```

The launcher and desktop entry are installed under `~/.local`.

## Build an AppImage

Download [linuxdeploy-x86_64.AppImage](https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/linuxdeploy-x86_64.AppImage) and make it executable. From the repository directory, run:

```sh
LINUXDEPLOY=/path/to/linuxdeploy-x86_64.AppImage \
./scripts/build-appimage.sh
```

The build creates `EluMonitor-x86_64.AppImage` in the project directory. The AppImage bundles GTK4 and libadwaita; NVIDIA drivers remain system-provided.

## Build from source on Windows

Install [MSYS2](https://www.msys2.org/), open **MSYS2 UCRT64**, and install the Rust toolchain, GTK4, and libadwaita packages listed in [the Windows build workflow](.github/workflows/windows.yml). In the UCRT64 shell run `cargo build --release --locked`; the resulting executable is `target/release/elumonitor.exe`. For a portable archive with the required DLLs and resources, use the automated Windows workflow or the GitHub release ZIP.
