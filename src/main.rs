use std::error::Error;
use std::fmt::format;
use std::io;

use cipher_playground::utils::io_utils;
use cipher_playground::utils::cipher_utils;
use cipher_playground::ciphers;
use cipher_playground::ciphers::*;
use wasm_bindgen::prelude::*;

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
#[allow(unused_macros)]
macro_rules! println {
    () => {
        ::cipher_playground::wasm_io::log_line("")
    };
    ($($arg:tt)*) => {
        ::cipher_playground::wasm_io::log_line(&format!($($arg)*))
    };
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
#[allow(unused_macros)]
macro_rules! eprintln {
    () => {
        ::cipher_playground::wasm_io::error_line("")
    };
    ($($arg:tt)*) => {
        ::cipher_playground::wasm_io::error_line(&format!($($arg)*))
    };
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Find OS/platform since I'm a tryhard
    let mut plat = String::new();
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    {
        // Classic browser / wasm-bindgen target
        plat = "web-wasm";
    }

    #[cfg(all(target_arch = "wasm32", any(target_os = "wasi", target_env = "p1", target_env = "p2")))]
    {
        // WASI (wasm32-wasip1, wasm32-wasip2, old wasm32-wasi, etc.)
        plat = "wasi";
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        // Normal native platforms
        plat = String::from(std::env::consts::OS);   // "linux", "windows", "macos", etc.
    }
    

    println!("{} {}", "cipher-playground v1.0.0", plat); // Version and program name :)
    println!("Select cipher/encryption: \n1: Caesar\n2: Vignère\n3: Atbash\n4: AES-128 (Advanced) (CBC only)"); //Cipher selection
    let cph_select: String = io_utils::prompt_user("Select: ");
    match cph_select.as_str() { // Calls function to handle each cipher
        "1" => { /* Caesar */ ciphers::caesar::handle_caesar(); }
        "2" => { /* Vigenère */ ciphers::vignere::handle_vignere(); }
        "3" => { /* Atbash */ ciphers::atbash::handle_atbash(); }
        "4" => { /* AES */ ciphers::aes::handle_aes(); }
        _ => {eprintln!("Unknown selection: {cph_select}"); std::process::exit(1)},
    }
    Ok(())
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn run_wasm() -> Result<(), JsValue> {
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    {
        // Main thread only boots xterm + the worker; the CLI runs in the worker
        // so prompt_user can block on Atomics.wait.
        if !cipher_playground::wasm_io::is_worker() {
            return Ok(());
        }
    }

    let mut plat = String::new();
    #[cfg(all(target_arch = "wasm32", any(target_os = "wasi", target_env = "p1", target_env = "p2")))]
    {
        // WASI (wasm32-wasip1, wasm32-wasip2, old wasm32-wasi, etc.)
        plat = String::from("wasi");
    }
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    {
        // Classic browser / wasm-bindgen target
        plat = String::from("web-wasm");
    }

    println!("{} {}", "cipher-playground v0.1.0", plat); // Version and program name :)
    println!("Select cipher/encryption: \n1: Caesar\n2: Vignère\n3: Atbash\n4: AES-128 (Advanced) (CBC only)"); //Cipher selection
    let cph_select: String = io_utils::prompt_user("Select: ");
    match cph_select.as_str() { // Calls function to handle each cipher
        "1" => { /* Caesar */ ciphers::caesar::handle_caesar(); }
        "2" => { /* Vigenère */ ciphers::vignere::handle_vignere(); }
        "3" => { /* Atbash */ ciphers::atbash::handle_atbash(); }
        "4" => { /* AES */ ciphers::aes::handle_aes(); }
        _ => {eprintln!("Unknown selection: {cph_select}"); std::process::exit(1)},
    }
    Ok(())
}
