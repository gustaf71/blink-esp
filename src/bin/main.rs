// no standard library and no regular fn main() in bare-metal devices
#![no_std]
#![no_main]

// import CpuClock, internal oscillators, dividers and clock signals
use esp_hal::clock::CpuClock;

// import the types for physical GPIO pin, voltage state (High(Low))
use esp_hal::gpio::{Level, Output, OutputConfig};

// import the main attribute macro when the device is power-on
use esp_hal::main;

// import types for measuring elapsed time, defining time 
use esp_hal::time::{Duration, Instant};

// import println macro
use esp_println::println;

// Defines the mandatory fallback function to prevent currupt data
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

// We need it for ESP-IDF bootloader to load the firmware from flash
esp_bootloader_esp_idf::esp_app_desc!();

// Set the boot entry point for starting address
#[main]

// --- RUNS ONCE (Init, Config, One-time Functions) ---
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    // Yellow built-in LED on D13 = GPIO48
    let mut led_builtin = Output::new(peripherals.GPIO48, Level::Low, OutputConfig::default());

    // Onboard RGB LED (Active-Low: High = OFF, Low = ON)
    let mut rgb_red = Output::new(peripherals.GPIO46, Level::High, OutputConfig::default());
    let mut rgb_green = Output::new(peripherals.GPIO0, Level::High, OutputConfig::default());
    let mut rgb_blue = Output::new(peripherals.GPIO45, Level::High, OutputConfig::default());

    let mut step = 0;

    // --- RUNS FOREVER (Continuous Behavior) ---
    loop {
        // Toggle the yellow D13 built-in LED
        led_builtin.toggle();

        // Cycle RGB LED: Red -> Green -> Blue -> Off
        match step % 4 {
            0 => {
                println!("Yellow D13 toggled | RGB: RED");
                rgb_red.set_low();
                rgb_green.set_high();
                rgb_blue.set_high();
            }
            1 => {
                println!("Yellow D13 toggled | RGB: GREEN");
                rgb_red.set_high();
                rgb_green.set_low();
                rgb_blue.set_high();
            }
            2 => {
                println!("Yellow D13 toggled | RGB: BLUE");
                rgb_red.set_high();
                rgb_green.set_high();
                rgb_blue.set_low();
            }
            _ => {
                println!("Yellow D13 toggled | RGB: OFF");
                rgb_red.set_high();
                rgb_green.set_high();
                rgb_blue.set_high();
            }
        }

        step += 1;

        let delay_start = Instant::now();
        while delay_start.elapsed() < Duration::from_millis(500) {}
    }
}
