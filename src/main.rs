// src/main.rs

// src/main.rs

#![no_std] // don't link Rust std lib
#![no_main] // disable all Rust entry points
#![feature(custom_test_frameworks)]
#![test_runner(unnamedOS::test_runner)]
#![reexport_test_harness_main = "test_main"]
#![feature(custom_test_frameworks)]
#![test_runner(unnamedOS::test_runner)]
#![reexport_test_harness_main = "test_main"]

use core::panic::PanicInfo;
use unnamedOS::println;
use unnamedOS::println;

/**
 * entry point to program, default for most systems
 * 'extern "C"' tells compiler to use C-style fxn calling
 * '!' return type is: don't return
 * linker looks for a fxn name `_start` by default
 */
/**
 * unsafe:
 * - still allows safety checks
 * - tells compiler ops are valid
 * - actions possible:
 *  - dereference raw pointer
 *  - call unsafe fxn or mthd
 *  - access/modify static var
 *  - implement unsafe trait
 *  - access fields of `union`
 */
#[unsafe(no_mangle)] // don't mangle name of '_start' fxn
pub extern "C" fn _start() -> ! {
    println!("Hello World{}", "!");

    #[cfg(test)]
    test_main();

    loop {}
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    #[cfg(test)]
    test_main();

    loop {}
}

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    loop {}
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    unnamedOS::test_panic_handler(info)
}

#[test_case]
fn trivial_assertion() {
    assert_eq!(1, 1);
}
