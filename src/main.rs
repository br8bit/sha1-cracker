use std::{
    env, error,
    fs::File,
    io::{BufRead, BufReader},
};

use sha1::{Digest, Sha1};

fn main() -> Result<(), Box<dyn error::Error>> {
    let args: Vec<String> = env::args().collect();

    const SHA1_HEX_LENGTH: usize = 40;

    println!("args {:?}", args);

    if args.len() != 3 {
        println!("Usage:");
        println!("sha1_cracker <wordlist.txt> <sha1_hash>");
        return Ok(());
    }

    let hash_to_crack = args[2].trim();
    assert!(
        hash_to_crack.len() == SHA1_HEX_LENGTH,
        "SHA1 hash is not valid"
    );

    let wordlist_file = File::open(&args[1])?;
    let reader = BufReader::new(&wordlist_file);

    for password in reader.lines() {
        let password = password?.trim().to_string();

        if hash_to_crack == hex::encode(Sha1::digest(password.as_bytes())) {
            println!("Password found: {}", password);
            return Ok(());
        }
    }

    println!("Password not found.");

    Ok(())
}
