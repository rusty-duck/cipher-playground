use std::error::Error;
use std::io;
mod utils;
mod ciphers;

use utils::io_utils;
use utils::cipher_utils::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cipher-playground v0.1.0-dev"); // Version and program name :)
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
