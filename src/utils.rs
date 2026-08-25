use std::io::{self, Write};

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
#[allow(unused_macros)]
macro_rules! println {
    () => {
        $crate::wasm_io::log_line("")
    };
    ($($arg:tt)*) => {
        $crate::wasm_io::log_line(&format!($($arg)*))
    };
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
#[allow(unused_macros)]
macro_rules! print {
    ($($arg:tt)*) => {
        $crate::wasm_io::write(&format!($($arg)*))
    };
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
#[allow(unused_macros)]
macro_rules! eprintln {
    () => {
        $crate::wasm_io::error_line("")
    };
    ($($arg:tt)*) => {
        $crate::wasm_io::error_line(&format!($($arg)*))
    };
}

pub mod io_utils {
    use std::io::Write;

    pub fn flush_stdout() {
        std::io::stdout().flush().unwrap();
    }

    #[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
    pub fn prompt_user(prompt: impl Into<String>) -> String {
        let mut input = String::new();
        print!("{}", prompt.into().as_str());
        flush_stdout();
        std::io::stdin().read_line(&mut input).expect("IO error");
        String::from(input.trim())
    }

    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    pub fn prompt_user(prompt: impl Into<String>) -> String {
        crate::wasm_io::prompt_user(&prompt.into())
    }
}

pub mod cipher_utils {
    use crate::utils::io_utils;
    use hex::*;

    pub fn ask_encdec()  -> bool { // Asking if the user wants to encode or decode
        let choice = io_utils::prompt_user("Encode or decode? [E/D]: ");
        choice == "E" || choice == "e"
    }
    pub fn workinprogress() { //Placeholder for cipher entries in development.
        println!("The selected cipher is in development.")
    }

    pub fn strhextobytes(str: String) -> Result<Vec<[u8; 16]>, Box<dyn std::error::Error>> {
        #[allow(unused_variables)] //Compiler/linter thingy so the warning doesn't annoy me here
        let hex_as_string: String = String::from(str.strip_prefix("0x").unwrap_or(&str));
        let mut decoded: Vec<u8> = decode(&hex_as_string).expect("Invalid hex");
        let remainder = decoded.len() % 16;
        if remainder != 0 {
            decoded.resize(decoded.len() + (16 - remainder), 0x00);
        }
        Ok(decoded
            .chunks_exact(16)
            .map(|chunk| chunk.try_into().unwrap())
            .collect())
    }
}