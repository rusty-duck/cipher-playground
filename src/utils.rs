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