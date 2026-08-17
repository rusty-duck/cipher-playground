use crate::utils::*;

pub mod caesar {
    use std::fmt::Error;
    use crate::utils;

    pub fn handle_caesar() {
        let is_enc = utils::cipher_utils::ask_encdec();
        if is_enc {
            /* Encode */
            let plaintxt = utils::io_utils::prompt_user("Enter plaintext (text to encode): ");
            let shift: i64 = utils::io_utils::prompt_user("Enter shift value 0-26: ").parse::<i64>().unwrap();
            let result: String = encode(&plaintxt, shift).unwrap();
            println!("Result: {result}");
        } 
        else { 
            /* Decode */
            let plaintxt = utils::io_utils::prompt_user("Enter ciphertext (text to decode): ");
            let shift: i64 = utils::io_utils::prompt_user("Enter shift value 0-26: ").parse::<i64>().unwrap();
            let result: String = encode(&plaintxt, 26 - shift).unwrap();
            println!("Result: {result}");
        }
    }

    pub fn encode(plaintext: &String, shift: i64) -> Result<String, Box<dyn std::error::Error>> {
        let alphabet: [char; 26] = ['a','b','c','d','e','f','g','h','i','j','k','l','m','n','o','p','q','r','s','t','u','v','w','x','y','z'];
        let mut result: String = String::new();
        for c in plaintext.chars() {
            let c_lower: char = c.to_ascii_lowercase();
            let is_upper: bool = c != c_lower;
            let mut c_shift: char = '\0';
            match alphabet.iter().position(|&item| item == c_lower) {
                Some(index) => {
                    c_shift = alphabet[(index as i64 + shift).rem_euclid(26) as usize];
                },
                None => { c_shift = c_lower },
            }
            result.push(if is_upper {
                c_shift.to_ascii_uppercase()
            } else {
                c_shift
            });
        }
        Ok(result)
    }
}

pub mod vignere {
    use crate::utils;
    pub fn handle_vignere() {
        let is_enc = utils::cipher_utils::ask_encdec();
        if is_enc {
            /* Encode */
            let plaintxt = utils::io_utils::prompt_user("Enter plaintext (text to encode): ");
            let key: String = utils::io_utils::prompt_user("Enter cipher key (alphabet only, no spaces, case-insensitive): ");
            let result: String = proc_ptext(&plaintxt, &key, false).unwrap();
            println!("Result: {result}");
        } 
        else { 
            /* Decode */
            let plaintxt = utils::io_utils::prompt_user("Enter ciphertext (text to decode): ");
            let key: String = utils::io_utils::prompt_user("Enter cipher key (lowercase alphabet only, no spaces, case-insensitive): ");
            if (!key.chars().all(char::is_alphabetic)) || key.to_ascii_lowercase() != key {
                panic!("Key contains non-alphabetic and/or non-lowercase characters. Aborting...");
            }
            let result: String = proc_ptext(&plaintxt, &key, true).unwrap();
            println!("Result: {result}");
        }
    }
    pub fn proc_ptext(plaintext: &String, key: &String, invert: bool) -> Result<String, Box<dyn std::error::Error>> {
        let alphabet: [char; 26] = ['a','b','c','d','e','f','g','h','i','j','k','l','m','n','o','p','q','r','s','t','u','v','w','x','y','z'];
        let mut result: String = String::new();
        let mut i = 0;
        for c in plaintext.chars() {
            let c_lower: char = c.to_ascii_lowercase();
            let is_upper: bool = c != c_lower;
            let mut c_shift: char = '\0';
            let key_processed: Vec<char> = key.to_ascii_lowercase().chars().collect();
            let mut shift: i64 = alphabet.iter().position(|&item| item == key_processed[i % key_processed.len()]).unwrap() as i64;
            if invert {shift = 26 - shift};
            match alphabet.iter().position(|&item| item == c_lower) {
                Some(index) => {
                    c_shift = alphabet[(index as i64 + shift).rem_euclid(26) as usize];
                    i += 1;
                },
                None => { c_shift = c_lower },
            }
            result.push(if is_upper {
                c_shift.to_ascii_uppercase()
            } else {
                c_shift
            });
        }
        Ok(result)
    }
}

pub mod atbash {
    use crate::utils;

    pub fn handle_atbash() {
        println!("Fun fact: You don't need to pick encode or decode because the Atbash cipher is its own inverse!");
        let plaintxt: String = utils::io_utils::prompt_user("Enter plaintext/ciphertext: ");
        let result: String = atbash_proc(plaintxt).unwrap();
        println!("Result: {result}");
    }
    pub fn atbash_proc(plaintext: String) -> Result<String, Box<dyn std::error::Error>> {
        let alphabet: [char; 26] = ['a','b','c','d','e','f','g','h','i','j','k','l','m','n','o','p','q','r','s','t','u','v','w','x','y','z'];
        let mut result: String = String::new();
        for c in plaintext.chars() {
            let c_lower: char = c.to_ascii_lowercase();
            let is_upper: bool = c != c_lower;
            match alphabet.iter().position(|&item| item == c_lower) {
                Some(index) => {
                    result.push(if is_upper { alphabet[25 - index].to_ascii_uppercase() } else { alphabet[25 - index] })
                },
                None => { result.push(c) },
            }
        }
        Ok(result)
    }
}

pub mod aes {
    
}