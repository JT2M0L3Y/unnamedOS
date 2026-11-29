// tests/basic_boot.rs

#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(unnamedOS::test_runner)]
#![reexport_test_harness_main = "test_main"]

use core::panic::PanicInfo;
use unnamedOS::println;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    test_main();

    loop {}
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    unnamedOS::test_panic_handler(info)
}

#[test_case]
fn test_println() {
    println!("test_println output");
}

// future test cases:
// CPU exceptions (invalid ops)
// page tables (modify memory regions)
// userspace progs (launch forbidden ops)
