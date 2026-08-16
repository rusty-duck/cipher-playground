use std::io;
mod utils;
mod ciphers;

use utils::io_utils;
use ciphers::*;

fn main() {
    println!("cipher-playground v1.0-dev"); // Version and program name :)
    println!("Select cipher/encryption: \n1: Caesar\n2: Vignère\n3: Atbash\n4: AES"); //Cipher selection
    let cph_select = io_utils::prompt_user("Select: ");
    // TODO: Add conditions for each cipher and run code from "ciphers" module based on the selection
}
