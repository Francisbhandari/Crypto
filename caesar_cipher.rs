use std::io::{self, Write};

fn encrypt(plaintext: &mut String, key: &i32){
    let mut encrypted = String::new();
    let shift = key.rem_euclid(26) as u8;

    for ch in plaintext.chars(){
        let mut new_ch = ch;
        if ch.is_ascii_uppercase(){
            new_ch = (b'A' + (ch as u8 - b'A' + shift) % 26) as char;
        }
        else if ch.is_ascii_lowercase(){
            new_ch = (b'a' + (ch as u8 - b'a' + shift) % 26) as char;
        }
        encrypted.push(new_ch);
    }
    *plaintext = encrypted;
}

fn decrypt(ciphertext: &mut String, key: &i32){
    let mut decrypted = String::new();
    let shift = key.rem_euclid(26) as u8;

    for ch in ciphertext.chars(){
        let mut new_ch = ch;
        if ch.is_ascii_uppercase(){
            new_ch = (b'A' + (ch as u8 - b'A' + 26 - shift) % 26) as char;
        }
        else if ch.is_ascii_lowercase(){
            new_ch = (b'a' + (ch as u8 - b'a' + 26 - shift) % 26) as char;
        }
        decrypted.push(new_ch);
    }
    *ciphertext = decrypted;
}

fn main(){
    let mut key = String::new();
    print!("Enter key: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut key).unwrap();
    let key = key.trim().parse::<i32>().unwrap();

    let mut plaintext = String::new();
    print!("Enter text: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut plaintext).unwrap();
    plaintext = plaintext.trim().to_string();

    let mut ch = String::new();
    print!("Wanna encrypt or decrypt (e/d): ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut ch).unwrap();
    let ch = ch.trim().chars().next().unwrap();

    if ch == 'e'{
        encrypt(&mut plaintext, &key);
        println!("Encrypted text: {}", plaintext);
    }
    else if ch == 'd'{
        decrypt(&mut plaintext, &key);
        println!("Decrypted text: {}", plaintext);
    }
    else{
        println!("Invalid choice");
    }
}
