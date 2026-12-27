use std::io::{self, Write};

fn make_digraphs(text: &str) -> Vec<[char; 2]>{
    let chars: Vec<char> = text.chars().map(|c| if c == 'J' {'I'} else{c}).collect();
    let mut digraphs = Vec::new();
    let mut i = 0;

    while i < chars.len(){
        let first = chars[i];
        if i+1 >=chars.len(){
            digraphs.push([first, 'X']);
        }
        else if first == chars[i+1]{
            digraphs.push([first, 'X']);
            i += 1;
        }
        else{
            digraphs.push([first, chars[i+1]]);
            i += 2;
        }
    }
    digraphs
}

fn encrypt(plaintext: &mut String, key: &[[char; 5]; 5]){
    let mut digraphs = make_digraphs(&plaintext);
    let mut encrypted_text = String::new();
    for pair in digraphs.iter_mut(){
        let mut first = pair[0];
        let mut second = pair[1];

       let (mut first_i, mut first_j, mut second_i, mut second_j): (usize, usize, usize, usize) = (0,0,0,0);

       let mut flag: bool = false;
        while first_i < 5{
            first_j = 0;
            while first_j < 5{
                if key[first_i][first_j] == first{
                    flag = true;
                    break;
                }
                first_j += 1;
            }
            if flag{
                break;
            }
            first_i += 1;
        }
        flag = false;
        while second_i < 5{
            second_j = 0;
            while second_j < 5{
                if key[second_i][second_j] == second{
                    flag = true;
                    break;
                }
                second_j += 1;
            }
            if flag{
                break; 
            }
            second_i += 1;
        }

        if first_i == second_i{
            first_j = (first_j + 1) % 5;
            second_j = (second_j + 1) % 5;
        }
        else if first_j == second_j{
            first_i = (first_i + 1) % 5;
            second_i = (second_i +1) % 5;
        }
        else{
            let temp = first_j;
            first_j = second_j;
            second_j = temp;
        }
        first = key[first_i][first_j];
        second = key[second_i][second_j];
        encrypted_text.push(first);
        encrypted_text.push(second);
    }
    *plaintext = encrypted_text;
}

fn decrypt(plaintext: &mut String, key: &[[char; 5]; 5]){
    let mut digraphs = make_digraphs(&plaintext);
    let mut decrypted_text = String::new();
    for pair in digraphs.iter_mut(){
        let mut first = pair[0];
        let mut second = pair[1];

       let (mut first_i, mut first_j, mut second_i, mut second_j): (usize, usize, usize, usize) = (0,0,0,0);

       let mut flag: bool = false;
        while first_i < 5{
            first_j = 0;
            while first_j < 5{
                if key[first_i][first_j] == first{
                    flag = true;
                    break;
                }
                first_j += 1;
            }
            if flag{
                break;
            }
            first_i += 1;
        }
        flag = false;
        while second_i < 5{
            second_j = 0;
            while second_j < 5{
                if key[second_i][second_j] == second{
                    flag = true;
                    break;
                }
                second_j += 1;
            }
            if flag{
                break; 
            }
            second_i += 1;
        }

        if first_i == second_i{
            first_j = (first_j + 4) % 5;
            second_j = (second_j + 4) % 5;
        }
        else if first_j == second_j{
            first_i = (first_i + 4) % 5;
            second_i = (second_i +4) % 5;
        }
        else{
            let temp = first_j;
            first_j = second_j;
            second_j = temp;
        }
        first = key[first_i][first_j];
        second = key[second_i][second_j];
        decrypted_text.push(first);
        decrypted_text.push(second);
    }
    *plaintext = decrypted_text;
}


fn main(){
    println!("Only uppercase supported");

    let mut key = String::new();
    print!("Enter key: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut key).unwrap();
    let key = key.trim().to_string().to_uppercase();
    
    //making polybius square
    let mut polybius_square: [[char; 5]; 5] = [[' '; 5]; 5];
    let mut alphabet = String::from("ABCDEFGHIKLMNOPQRSTUVWXYZ");
    let mut result = String::new();

    for letter in key.chars(){
        let letter = if letter == 'J' {'I'} else {letter};
        if !result.contains(letter){
            result.push(letter);
        }
        alphabet.retain(|x| x != letter);
    }
    for letter in alphabet.chars(){
        result.push(letter);
    }
    let mut k: usize = 0;
    for i in 0..5{
        for j in 0..5{
            polybius_square[i][j] = result.chars().nth(k).unwrap();
            k += 1;
        }
    }
    
    let mut text = String::new();
    print!("Enter the text: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut text).unwrap();
    text = text.trim().to_string().to_uppercase();

    text = text.replace('J', "I");

    let mut ch = String::new();
    print!("Encrypt or Decrypt (e/d): ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut ch).unwrap();
    let ch = ch.trim().chars().next().unwrap();

    if ch == 'e' || ch == 'E'{
        encrypt(&mut text, &polybius_square);
        println!("Encrypted text: {}", text);
    }
    else if ch == 'd' || ch == 'D'{
        decrypt(&mut text, &polybius_square);
        println!("Decrypted text: {}", text);
    }
    else{
        println!("Invalid choice");
    }
}
