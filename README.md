# Arduino Nano ESP32 Blinky (Bare-Metal Rust)

A bare-metal (`#![no_std]`) Rust firmware example for the **Arduino Nano ESP32** using [`esp-hal`](https://github.com).

This project toggles the built-in yellow **D13** LED while cycling the onboard **RGB LED** through Red, Green, Blue, and Off every 500 ms—with live status output over USB serial.

---

## ⚠️ Hardware Compatibility

This repository is specifically configured for the **Arduino Nano ESP32** (ESP32-S3).

> **Note for other ESP32-S3 boards:** While this code will compile for other ESP32-S3 variants (such as the `ESP32-S3-DevKitC-1`), different manufacturers route onboard LEDs to different pins—or use addressable WS2812 NeoPixels instead of discrete RGB pins. If you use a different ESP32-S3 board, update the GPIO pin assignments in `src/bin/main.rs` to match your board's schematic.

### Arduino Nano ESP32 Pinout Used

Because `esp-hal` uses raw ESP32-S3 `GPIO` numbers rather than Arduino's remapped `D` pin labels, the onboard LEDs map as follows:

| LED                     | Arduino Label         | ESP32-S3 Pin | Logic Type                |
|:----------------------- |:--------------------- |:------------ |:------------------------- |
| **Built-in Yellow LED** | `D13` (`LED_BUILTIN`) | `GPIO48`     | Active-High (`High` = ON) |
| **RGB LED — Red**       | `LEDR`                | `GPIO46`     | Active-Low (`Low` = ON)   |
| **RGB LED — Green**     | `LEDG`                | `GPIO0`      | Active-Low (`Low` = ON)   |
| **RGB LED — Blue**      | `LEDB`                | `GPIO45`     | Active-Low (`Low` = ON)   |

---

## 🛠️ Prerequisites

1. **Espressif Rust Toolchain (`espup`):**
   Install the Xtensa Rust toolchain required for the ESP32-S3:
   
   ```bash
   cargo install espup
   espup install
   ```
   
   *(Make sure to source the generated export file—e.g., `~/export-esp.sh` on Linux/macOS or restart your terminal on Windows—so `xtensa-esp32s3-none-elf` is in your `PATH`.)*

2. **`espflash`:**
   Install the flashing and serial monitor tool:
   
   ```bash
   cargo install espflash
   ```

---

## 🚀 Building & Flashing

1. **Clone the repository:**
   
   ```bash
   git clone https://github.com/gustaf71/blink-esp.git
   cd <blink-esp>
   ```

2. **Connect your Arduino Nano ESP32** via USB.
   *(Tip: If the board is currently running Arduino C++ firmware and doesn't enter bootloader mode automatically, briefly connect the **`B1`** pin to **`GND`** and press **`RST`** before flashing.)*

3. **Compile, flash, and open the serial monitor:**
   
   ```bash
   cargo run --release
   ```

### Expected Serial Output

```text
Yellow D13 toggled | RGB: RED
Yellow D13 toggled | RGB: GREEN
Yellow D13 toggled | RGB: BLUE
Yellow D13 toggled | RGB: OFF
```

---

## 📂 Project Structure

```text
├── .cargo/
│   └── config.toml   # ESP32-S3 target & espflash runner configuration
├── src/
│   ├── bin/
│   │   └── main.rs   # Hardware initialization & main blink loop
│   └── lib.rs        # Shared library code & reusable modules
├── build.rs          # Linker script setup for ESP32-S3 memory layout
├── Cargo.toml        # Crate dependencies & build profiles
└── Cargo.lock        # Locked dependency versions
```

---

## 📄 License

This project is open source and available under the [MIT License](LICENSE).
