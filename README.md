# Storm Triangles

A lightweight `no_std` Rust animation for the **Raspberry Pi Pico (RP2040)** and an **SSD1306 128x64 OLED** display, built on the Embassy async embedded framework.

Eleven 3D-rotating triangles gently pulse in place before being periodically swept up into a drifting vortex.

## Features

- **Async Embedded Rust**: Powered by `embassy-executor` and `embassy-rp` with non-blocking I2C transfers.
- **3D Projection**: Real-time 3D rotation (`spin`, `tilt_x`, `tilt_y`) projected onto a 1-bit monochrome display using `libm`.
- **Dynamic Vortex Physics**: Smooth interpolation between home positions and a swirling, drifting tornado center.
- **Fast I2C**: Configured for 1 MHz Fast Mode Plus I2C communication for high frame rates.

## Hardware & Wiring

### Components

- Raspberry Pi Pico (or any RP2040 board)
- SSD1306 128x64 I2C OLED display

### Pinout (`I2C0`)

| SSD1306 Pin | RP2040 Pin | Function   |
| :---------- | :--------- | :--------- |
| **GND**     | GND        | Ground     |
| **VCC**     | 3V3 (OUT)  | 3.3V Power |
| **SDA**     | GP16       | I2C0 Data  |
| **SCL**     | GP17       | I2C0 Clock |

## Getting Started

### Prerequisites

1. Install the Rust toolchain via `rustup`.
2. Add the ARM Cortex-M0+ target:
   ```bash
   rustup target add thumbv6m-none-eabi
   ```
3. Install a flashing tool such as `probe-rs` or `elf2uf2-rs`:
   ```bash
   cargo install probe-rs-tools
   ```

### Build & Run

Clone the repository and flash the firmware to your RP2040:

```bash
git clone <repository-url>
cd storm-triangles
cargo run --release
```

_(Note: Ensure your `.cargo/config.toml` has the target set to `thumbv6m-none-eabi` and a configured runner such as `probe-rs run --chip RP2040`.)_

## License

This project is licensed under the MIT License. See the `LICENSE` file for details.
