use std::io::{self, Write};

fn encrypt(plaintext: &mut String, key: &str){
    let mut encrypted = String::new();
    let key_size = key.len();
    let key = key.as_bytes();

    let mut i: usize = 0;

    for ch in plaintext.chars(){
        let mut new_ch = ch;
        if ch.is_ascii_uppercase(){
            let k = key[i] - b'A';

            new_ch = (b'A' + ((ch as u8 - b'A') + k) % 26) as char;
            i += 1;
            i = i%key_size;
        }
        encrypted.push(new_ch);
   }
    *plaintext = encrypted;
}

fn decrypt(ciphertext: &mut String, key: &str){
    let mut decrypted = String::new();
    let key_size = key.len();
    let key = key.as_bytes();

    let mut i: usize = 0;

    for ch in ciphertext.chars(){
        let mut new_ch = ch;
        if ch.is_ascii_uppercase(){
            let k = key[i] - b'A';
            new_ch = (b'A' + ((ch as u8 - b'A') + 26 - k) % 26) as char;
            i += 1;
            i = i%key_size;
        }
        decrypted.push(new_ch);
    }
    *ciphertext = decrypted;
}

fn main(){
    println!("We will use uppercase only. Enter key and text in uppercase.");
    let mut key = String::new();
    print!("Enter key: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut key).unwrap();
    key = key.trim().to_string();

    let mut plaintext = String::new();
    print!("Enter the text: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut plaintext).unwrap();
    plaintext = plaintext.trim().to_string();

    let mut ch = String::new();
    print!("Wanna encrypt or decrypt (e/d): ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut ch).unwrap();
    let ch = ch.trim().chars().next().unwrap();

    if ch == 'e' || ch == 'E'{
        encrypt(&mut plaintext, &key);
        println!("Encrypted text: {}", plaintext);
    }
    else if ch == 'd' || ch == 'D'{
        decrypt(&mut plaintext, &key);
        println!("Decrypted text: {}", plaintext);
    }
    else{
        println!("Invalid choice");
    }
}
