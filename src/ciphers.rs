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

}

pub mod atbash {

}

pub mod aes {

}