use std::io;
mod utils;
mod ciphers;

use utils::io_utils;
use utils::cipher_utils::*;

fn main() {
    println!("cipher-playground v1.0-dev"); // Version and program name :)
    println!("Select cipher/encryption: \n1: Caesar\n2: Vignère\n3: Atbash\n4: AES (Advanced)"); //Cipher selection
    let cph_select = io_utils::prompt_user("Select: ");
    match cph_select.as_str() { // Calls function to handle each cipher
        "1" => { /* Caesar */ ciphers::caesar::handle_caesar(); }
        "2" => { /* Vigenère */ ciphers::vignere::handle_vignere(); }
        "3" => { /* Atbash */ ciphers::atbash::handle_atbash(); }
        "4" => { /* AES */ utils::cipher_utils::workinprogress(); }
        _ => {eprintln!("Unknown selection: {cph_select}"); std::process::exit(1)},
    }
 
}
