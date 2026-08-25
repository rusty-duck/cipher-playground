use crate::utils::*;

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

pub mod caesar {
    use std::fmt::Error;
    use crate::utils;
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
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

    fn encode(plaintext: &String, shift: i64) -> Result<String, Box<dyn std::error::Error>> {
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
    use std::{error::Error, string::ParseError};
    use crate::utils;
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub fn handle_vignere() {
        let is_enc = utils::cipher_utils::ask_encdec();
        if is_enc {
            /* Encode */
            let plaintxt = utils::io_utils::prompt_user("Enter plaintext (text to encode): ");
            let key: String = utils::io_utils::prompt_user("Enter cipher key (alphabet only, no spaces, case-insensitive): ");
            if (!key.chars().all(char::is_alphabetic)) || key.to_ascii_lowercase() != key {
                panic!("Key contains non-alphabetic and/or non-lowercase characters. Aborting...");
            }
            let result: String = proc_ptext(&plaintxt, &key, false).unwrap();
            println!("Result: {result}");
        } 
        else { 
            /* Decode */
            let plaintxt = utils::io_utils::prompt_user("Enter ciphertext (text to decode): ");
            let key: String = utils::io_utils::prompt_user("Enter cipher key (lowercase alphabet only, no spaces, case-insensitive): ");
            if (!key.chars().all(char::is_alphabetic)) || key.to_ascii_lowercase() != key {
                eprintln!("Key contains non-alphabetic and/or non-lowercase characters. Aborting...");
                std::process::exit(1);
            }
            let result: String = proc_ptext(&plaintxt, &key, true).unwrap();
            println!("Result: {result}");
        }
    }
    fn proc_ptext(plaintext: &String, key: &String, invert: bool) -> Result<String, Box<dyn std::error::Error>> {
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
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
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
    use crate::utils;
    use hex::*;
    use rand::{RngExt, TryRng};
    use wasm_bindgen::prelude::*;

    const RCON: [u8; 11] = [
        0x00, 
        0x01, 0x02, 0x04, 0x08, 0x10,
        0x20, 0x40, 0x80, 0x1B, 0x36,
    ];

    fn pkcs7_pad(data: &mut Vec<u8>) {
        let n = 16 - (data.len() % 16);
        data.extend(std::iter::repeat(n as u8).take(n));
    }

    fn pkcs7_unpad(data: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        if data.is_empty() {
            return Err("Invalid PKCS#7 padding: empty input".into());
        }
        if data.len() % 16 != 0 {
            return Err("Invalid PKCS#7 padding: length is not a multiple of 16".into());
        }
        let n = *data.last().unwrap() as usize;
        if n == 0 || n > 16 || n > data.len() {
            return Err("Invalid PKCS#7 padding".into());
        }
        let pad_start = data.len() - n;
        if data[pad_start..].iter().any(|&b| b != n as u8) {
            return Err("Invalid PKCS#7 padding".into());
        }
        Ok(data[..pad_start].to_vec())
    }

    fn to_blocks(data: &[u8]) -> Vec<[u8; 16]> {
        data.chunks_exact(16)
            .map(|chunk| chunk.try_into().unwrap())
            .collect()
    }

    fn parse_hex_bytes(s: &str) -> Vec<u8> {
        let hex_as_string = s.strip_prefix("0x").unwrap_or(s);
        decode(hex_as_string).expect("Invalid hex")
    }

    #[wasm_bindgen]
    pub fn handle_aes() {
		let is_enc: bool = utils::cipher_utils::ask_encdec();
		let mut input_type: String = utils::io_utils::prompt_user("Select input method of cipher/plaintext\n1: Hex\n2: Text\nEnter choice: ");
		let mut raw: Vec<u8> = match input_type.as_str() {
			"1" => { /* Hex */
				let hex_as_string_unclean: String = utils::io_utils::prompt_user("Enter hex cipher/plain text (no delimiter): ");
				parse_hex_bytes(&hex_as_string_unclean)
			}
			"2" => { /* Text */
				let text_input: String = utils::io_utils::prompt_user("Enter text cipher/plaintext: ");
				text_input.into_bytes()
			}
			_ => {
				eprintln!("Unknown selection: {input_type}");
				std::process::exit(1);
			}
		};
		// PKCS#7 on encrypt so the last block is always a full 16 bytes and padding is reversible.
		// Ciphertext on decrypt must already be a multiple of the block size — do not pad it.
		if is_enc {
			pkcs7_pad(&mut raw);
		} else if raw.is_empty() || raw.len() % 16 != 0 {
			eprintln!("Ciphertext length must be a non-zero multiple of 16 bytes.");
			std::process::exit(1);
		}
		let plaintext: Vec<[u8; 16]> = to_blocks(&raw);
		input_type = utils::io_utils::prompt_user("Select input method of key\n1: Hex\n2: Text\nEnter choice: ");
		let mut key: Vec<[u8; 16]> = Vec::new(); // still lazy, still Vec because why not
		match input_type.as_str() {
			"1" => { /* Hex */
				let hex_as_string_unclean: String = utils::io_utils::prompt_user("Enter hex (no delimiter): ");
				key = utils::cipher_utils::strhextobytes(hex_as_string_unclean).unwrap();
			}
			"2" => { /* Text */
				let text_input: String = utils::io_utils::prompt_user("Enter text: ");
				let mut decoded: Vec<u8> = text_input.into_bytes();
				let remainder = decoded.len() % 16;
				if remainder != 0 {
					decoded.resize(decoded.len() + (16 - remainder), 0x00);
				}
				key = decoded
					.chunks_exact(16)
					.map(|chunk| chunk.try_into().unwrap())
					.collect();
			}
			_ => {
				eprintln!("Unknown selection: {input_type}");
				std::process::exit(1);
			}
		}
		let mut iv: [u8; 16] = [0u8; 16];
		if matches!(utils::io_utils::prompt_user("Generate or type in IV (Initialization Vector) [g/t]: ").as_str(), "G" | "g") {
			// Generate IV
			rand::rng().try_fill_bytes(&mut iv).unwrap();
		} else {
			let hex_as_string_unclean: String = utils::io_utils::prompt_user("Enter the hex for the IV (32 hex digits): ");
			let iv_vec: Vec<[u8; 16]> = utils::cipher_utils::strhextobytes(hex_as_string_unclean).unwrap();
			if iv_vec.len() == 1 {
				iv = iv_vec[0];
			} else {
				panic!("IV input was more than 16 bytes. Aborting...");
			}
		}
		let result = handle_algo(plaintext, key, iv, is_enc).unwrap();
		println!("IV: {}", encode(iv));
		if is_enc {
			println!("Result: {}", encode(&result));
		} else if result.is_empty() {
			println!("Result: ");
		} else {
			let unpadded = pkcs7_unpad(&result).unwrap();
			match String::from_utf8(unpadded) {
				Ok(s) => println!("Result: {s}"),
				Err(e) => println!("Result: {}", encode(e.into_bytes())),
			}
		}
	}

    fn handle_algo(input: Vec<[u8; 16]>, key: Vec<[u8; 16]>, iv: [u8; 16], is_enc: bool) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let key_single: [u8; 16] = key[0];
        let mut r: Vec<u8> = Vec::new();
        if is_enc {
            r = encrypt(input, key_single, iv).unwrap();
        } else {
            r = decrypt(input, key_single, iv).unwrap();
        }
        Ok(r)
    }

    fn encrypt(plaintext: Vec<[u8; 16]>, key: [u8; 16], iv: [u8; 16]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let sbox = gen_sbox(false);
        let roundk = key_sched(&key, &sbox);

        let mut ciphertext = plaintext.clone();
        let mut prev = iv.clone();
        
        for block in &mut ciphertext {
            add_blocks(block, &prev);
            for i in 0..11 {
                if i != 0 {
                    sub_bytes(block, &sbox);
                    shift_rows(block, false);
                    if i != 10 {
                        mix_columns(block, false);
                    }
                }
                add_blocks(block, &roundk[i]);
            }
            prev = *block;
        }

        Ok(ciphertext.into_iter().flatten().collect())
    }

    fn decrypt(ciphertext: Vec<[u8; 16]>, key: [u8; 16], iv: [u8; 16]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        // Key expansion always uses the forward S-box (SubWord), even when decrypting.
        let sbox = gen_sbox(false);
        let inv_sbox = gen_sbox(true);
        let roundk = key_sched(&key, &sbox);

        let mut plaintext = ciphertext.clone();
        let mut prev = iv;

        for block in &mut plaintext {
            // CBC: XOR with the previous *ciphertext* block (or IV), not the recovered plaintext.
            let cipher_block = *block;
            for i in (0..11).rev() {
                add_blocks(block, &roundk[i]);
                if i != 0 {
                    if i != 10 {
                        mix_columns(block, true);
                    }
                    shift_rows(block, true);
                    sub_bytes(block, &inv_sbox);
                }
            }
            add_blocks(block, &prev);
            prev = cipher_block;
        }

        Ok(plaintext.into_iter().flatten().collect())
    }

    fn add_blocks(a: &mut [u8; 16], b: &[u8; 16]) {
        for i in 0..16 {
            a[i] = a[i] ^ b[i];
        }
    }

    fn xtime(b: u8) -> u8 {
        let mut r = b << 1;
        if b & 0x80 != 0 {
            r ^= 0x1B;
        }
        r
    }

    fn gf_mul(mut a: u8, mut b: u8) -> u8 {
        let mut p = 0u8;
        for _ in 0..8 {
            if b & 1 != 0 {
                p ^= a;
            }
            let hi = a & 0x80;
            a <<= 1;
            if hi != 0 {
                a ^= 0x1B;
            }
            b >>= 1;
        }
        p
    }

    fn gf_inv(a: u8) -> u8 {
        if a == 0 {
            return 0;
        }
        for i in 1..=255u8 {
            if gf_mul(a, i) == 1 {
                return i;
            }
        }
        unreachable!()
    }

    fn affine_transform(b: u8) -> u8 {
        let mut r = 0u8;
        for i in 0..8 {
            let bit = ((b >> i) & 1)
                ^ ((b >> ((i + 4) % 8)) & 1)
                ^ ((b >> ((i + 5) % 8)) & 1)
                ^ ((b >> ((i + 6) % 8)) & 1)
                ^ ((b >> ((i + 7) % 8)) & 1)
                ^ ((0x63 >> i) & 1);
            r |= bit << i;
        }
        r
    }

    fn gen_sbox(inverse: bool) -> [u8; 256] {
        let mut sbox = [0u8; 256];
        let mut inv_sbox = [0u8; 256];
        for i in 0..256 {
            let inv = gf_inv(i as u8);
            sbox[i] = affine_transform(inv);
            inv_sbox[sbox[i] as usize] = i as u8;
        }
        if inverse { inv_sbox } else { sbox }
    }

    fn sub_bytes(s: &mut [u8; 16], sbox: &[u8; 256]) {
        for i in 0..16 {
            s[i] = sbox[s[i] as usize];
        }
    }

    fn shift_rows(s: &mut [u8; 16], inverse: bool) {
        //s[row + 4*col]
        if inverse {
            // row 1
            let t = s[13];
            s[13] = s[9];
            s[9]  = s[5];
            s[5]  = s[1];
            s[1]  = t;

            // row 2
            let t0 = s[2];
            let t1 = s[6];
            s[2]  = s[10];
            s[6]  = s[14];
            s[10] = t0;
            s[14] = t1;

            // row 3
            let t = s[3];
            s[3]  = s[7];
            s[7]  = s[11];
            s[11] = s[15];
            s[15] = t;
        } else {
            // row 1
            let t = s[1];
            s[1] = s[5];
            s[5] = s[9];
            s[9] = s[13];
            s[13] = t;
            // row 2
            let t0 = s[2];
            let t1 = s[6];
            s[2] = s[10];
            s[6] = s[14];
            s[10] = t0;
            s[14] = t1;
            // row 3
            let t = s[15];
            s[15] = s[11];
            s[11] = s[7];
            s[7] = s[3];
            s[3] = t;
        }
    }

    fn mix_columns(s: &mut [u8; 16], inverse: bool) {
        if inverse {
            for c in 0..4 {
                let i = 4 * c;
                let a0 = s[i];
                let a1 = s[i+1];
                let a2 = s[i+2];
                let a3 = s[i+3];
                s[i]   = gf_mul(a0, 0x0E) ^ gf_mul(a1, 0x0B) ^ gf_mul(a2, 0x0D) ^ gf_mul(a3, 0x09);
                s[i+1] = gf_mul(a0, 0x09) ^ gf_mul(a1, 0x0E) ^ gf_mul(a2, 0x0B) ^ gf_mul(a3, 0x0D);
                s[i+2] = gf_mul(a0, 0x0D) ^ gf_mul(a1, 0x09) ^ gf_mul(a2, 0x0E) ^ gf_mul(a3, 0x0B);
                s[i+3] = gf_mul(a0, 0x0B) ^ gf_mul(a1, 0x0D) ^ gf_mul(a2, 0x09) ^ gf_mul(a3, 0x0E);
            }
        } else {
            for c in 0..4 {
                let i = 4 * c;
                let a0 = s[i];
                let a1 = s[i+1];
                let a2 = s[i+2];
                let a3 = s[i+3];
                s[i]   = gf_mul(a0, 0x02) ^ gf_mul(a1, 0x03) ^ a2 ^ a3;
                s[i+1] = a0 ^ gf_mul(a1, 0x02) ^ gf_mul(a2, 0x03) ^ a3;
                s[i+2] = a0 ^ a1 ^ gf_mul(a2, 0x02) ^ gf_mul(a3, 0x03);
                s[i+3] = gf_mul(a0, 0x03) ^ a1 ^ a2 ^ gf_mul(a3, 0x02);
            }
        }
    }

    fn key_sched(key: &[u8; 16], sbox: &[u8; 256]) -> [[u8; 16]; 11] {
        let mut w = [[0u8; 4]; 44];
        for i in 0..4 {
            w[i] = [key[4*i], key[4*i+1], key[4*i+2], key[4*i+3]];
        }
        
        for i in 4..44 {
            let mut temp = w[i-1];
            if i % 4 == 0 {
                // RotWord
                temp = [temp[1], temp[2], temp[3], temp[0]];
                // SubWord
                for b in &mut temp {
                    *b = sbox[*b as usize];
                }
                temp[0] ^= RCON[i / 4];
            }
            for j in 0..4 {
                w[i][j] = w[i-4][j] ^ temp[j];
            }
        }

        let mut round_keys = [[0u8; 16]; 11];
        for r in 0..11 {
            for c in 0..4 {
                round_keys[r][4*c .. 4*c+4].copy_from_slice(&w[4*r + c]);
            }
        }
        round_keys
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn pkcs7_pads_partial_block() {
            let mut d = vec![1, 2, 3];
            pkcs7_pad(&mut d);
            assert_eq!(d.len(), 16);
            assert_eq!(&d[..3], &[1, 2, 3]);
            assert_eq!(&d[3..], &[13u8; 13]);
        }

        #[test]
        fn pkcs7_pads_aligned_block() {
            let mut d = vec![0u8; 16];
            pkcs7_pad(&mut d);
            assert_eq!(d.len(), 32);
            assert_eq!(&d[16..], &[16u8; 16]);
        }

        #[test]
        fn pkcs7_roundtrip() {
            let original = b"hello".to_vec();
            let mut padded = original.clone();
            pkcs7_pad(&mut padded);
            assert_eq!(pkcs7_unpad(&padded).unwrap(), original);
        }

        #[test]
        fn pkcs7_rejects_bad_padding() {
            assert!(pkcs7_unpad(&[]).is_err());
            assert!(pkcs7_unpad(&[0u8; 16]).is_err());
            let mut bad = vec![0u8; 16];
            bad[15] = 4;
            assert!(pkcs7_unpad(&bad).is_err());
        }

        #[test]
        fn aes128_ecb_nist_fips197() {
            // FIPS-197 Appendix C.1; IV of zeros makes single-block CBC match ECB.
            let plaintext = vec![[
                0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77,
                0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff,
            ]];
            let key = [
                0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07,
                0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
            ];
            let iv = [0u8; 16];
            let ct = encrypt(plaintext.clone(), key, iv).unwrap();
            assert_eq!(
                ct,
                [
                    0x69, 0xc4, 0xe0, 0xd8, 0x6a, 0x7b, 0x04, 0x30,
                    0xd8, 0xcd, 0xb7, 0x80, 0x70, 0xb4, 0xc5, 0x5a,
                ]
            );
            let pt = decrypt(to_blocks(&ct), key, iv).unwrap();
            assert_eq!(pt, plaintext.into_iter().flatten().collect::<Vec<u8>>());
        }

        #[test]
        fn aes128_cbc_nist_sp800_38a() {
            let key = [
                0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6,
                0xab, 0xf7, 0x15, 0x88, 0x09, 0xcf, 0x4f, 0x3c,
            ];
            let iv = [
                0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07,
                0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0e, 0x0f,
            ];
            let plaintext = vec![
                0x6b, 0xc1, 0xbe, 0xe2, 0x2e, 0x40, 0x9f, 0x96,
                0xe9, 0x3d, 0x7e, 0x11, 0x73, 0x93, 0x17, 0x2a,
                0xae, 0x2d, 0x8a, 0x57, 0x1e, 0x03, 0xac, 0x9c,
                0x9e, 0xb7, 0x6f, 0xac, 0x45, 0xaf, 0x8e, 0x51,
                0x30, 0xc8, 0x1c, 0x46, 0xa3, 0x5c, 0xe4, 0x11,
                0xe5, 0xfb, 0xc1, 0x19, 0x1a, 0x0a, 0x52, 0xef,
                0xf6, 0x9f, 0x24, 0x45, 0xdf, 0x4f, 0x9b, 0x17,
                0xad, 0x2b, 0x41, 0x7b, 0xe6, 0x6c, 0x37, 0x10,
            ];
            let expected_ct = vec![
                0x76, 0x49, 0xab, 0xac, 0x81, 0x19, 0xb2, 0x46,
                0xce, 0xe9, 0x8e, 0x9b, 0x12, 0xe9, 0x19, 0x7d,
                0x50, 0x86, 0xcb, 0x9b, 0x50, 0x72, 0x19, 0xee,
                0x95, 0xdb, 0x11, 0x3a, 0x91, 0x76, 0x78, 0xb2,
                0x73, 0xbe, 0xd6, 0xb8, 0xe3, 0xc1, 0x74, 0x3b,
                0x71, 0x16, 0xe6, 0x9e, 0x22, 0x22, 0x95, 0x16,
                0x3f, 0xf1, 0xca, 0xa1, 0x68, 0x1f, 0xac, 0x09,
                0x12, 0x0e, 0xca, 0x30, 0x75, 0x86, 0xe1, 0xa7,
            ];
            let ct = encrypt(to_blocks(&plaintext), key, iv).unwrap();
            assert_eq!(ct, expected_ct);
            let pt = decrypt(to_blocks(&ct), key, iv).unwrap();
            assert_eq!(pt, plaintext);
        }

        #[test]
        fn aes_cbc_pkcs7_roundtrip() {
            let mut raw = b"hello, aes!".to_vec();
            pkcs7_pad(&mut raw);
            let key = *b"0123456789abcdef";
            let iv = *b"abcdefghijklmnop";
            let ct = encrypt(to_blocks(&raw), key, iv).unwrap();
            let pt = decrypt(to_blocks(&ct), key, iv).unwrap();
            assert_eq!(pkcs7_unpad(&pt).unwrap(), b"hello, aes!");
        }
    }
}