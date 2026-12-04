#![no_std]
#![no_main]

use esp_hal::clock::CpuClock;
use esp_hal::gpio::{Level, Output, OutputConfig};
use esp_hal::main;
use esp_hal::time::{Duration, Instant};
use esp_println::println;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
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
