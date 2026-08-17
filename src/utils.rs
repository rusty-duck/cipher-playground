use std::io::{self, Write};
pub mod io_utils {
    use std::io::Write;

    pub fn flush_stdout() {
        std::io::stdout().flush().unwrap();
    }
    pub fn prompt_user(prompt: impl Into<String>) -> String {
        let mut input = String::new();
        print!("{}", prompt.into().as_str());
        flush_stdout();
        std::io::stdin().read_line(&mut input).expect("IO error");
        String::from(input.trim())
    }
}

pub mod cipher_utils {
    use crate::utils::io_utils;

    pub fn ask_encdec()  -> bool { // Asking if the user wants to encode or decode
        let choice = io_utils::prompt_user("Encode or decode? [E/D]: ");
        choice == "E" || choice == "e"
    }
    pub fn workinprogress() { //Placeholder for cipher entries in development.
        println!("The selected cipher is in development.")
    }
}