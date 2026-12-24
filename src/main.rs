mod ciphers;
mod utils;

use crate::utils::io_utils;

use crossterm::event::{read, Event, KeyCode};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Find OS/platform since I'm a tryhard
    let mut plat = String::new();
    {
        plat = String::from(std::env::consts::OS);   // "linux", "windows", "macos", etc.
    }
    

    println!("{} {}", "cipher-playground v1.0.0", plat); // Version and program name :)
    println!("Select cipher/encryption: \n1: Caesar\n2: Vignère\n3: Atbash\n4: AES-128 (Advanced) (CBC only)"); //Cipher selection
    print!("Select: ");
    io_utils::flush_stdout();

    let cph_select;

    enable_raw_mode()?;
    
    loop {
        if let Event::Key(key) = read()? {
            cph_select = key.code.as_char().unwrap_or('\0');
            break;
            /*
            if key.code == KeyCode::Char('q') {
                break;
            }
            */
        }
    }
    
    disable_raw_mode()?;
    println!();
    match cph_select { // Calls function to handle each cipher
        '1' => { /* Caesar */ ciphers::caesar::handle_caesar(); }
        '2' => { /* Vigenère */ ciphers::vignere::handle_vignere(); }
        '3' => { /* Atbash */ ciphers::atbash::handle_atbash(); }
        '4' => { /* AES */ ciphers::aes::handle_aes(); }
        _ => {eprintln!("Unknown selection: {cph_select}"); std::process::exit(1)},
    }

    // This is for users that didn't open the program through the terminal.
    println!("Type q to quit program. (Or just close the terminal :D)");
    println!("Note: This is for users that didn't open the program through the terminal/CLI.");
    //In case you didn't know, for those people, when the program exits, the terminal disappears, and so does the text.
    enable_raw_mode()?;
    
    loop {
        if let Event::Key(key) = read()? {
            if key.code == KeyCode::Char('q') {
                break;
            }
        }
    }
    
    disable_raw_mode()?;
    
    Ok(())
}
