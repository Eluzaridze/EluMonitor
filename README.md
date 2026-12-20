# EluMonitor

A modern Linux system monitor built with Rust, GTK4, and libadwaita.

EluMonitor presents live CPU, memory, NVIDIA GPU, network, storage, and temperature data in a compact dashboard, with a separate view for the busiest processes.

## Features

- Live CPU and per-thread utilization, frequency, and load average
- Memory and swap usage with rolling history graphs
- NVIDIA GPU utilization, VRAM, temperature, power, and fan speed through NVML
- Network throughput and cumulative transfer totals
- Mounted filesystem usage and available hardware temperature sensors
- Processes sorted by CPU use, with memory and PID details
- Native GTK4/libadwaita interface and dark/light theme support

## Build and run

On Arch Linux, install the GTK development packages and Rust toolchain:

```sh
sudo pacman -S --needed rust gtk4 libadwaita pkgconf
cargo run --release
```

NVIDIA metrics are available when the proprietary driver and NVML are installed. The rest of the monitor works without NVIDIA hardware.

## Install for the current user

```sh
./install.sh
```

The launcher and desktop entry are installed under `~/.local`.

## Build an AppImage

Install `linuxdeploy`, then run:

```sh
LINUXDEPLOY=/path/to/linuxdeploy-x86_64.AppImage \
./scripts/build-appimage.sh
```

The build creates `EluMonitor-x86_64.AppImage` in the project directory.
