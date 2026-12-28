use std::fs::File;
use std::io::{BufRead, BufReader,ErrorKind, Write};

//use std::fs::File;
//use std::io::{ErrorKind, Write};

fn write_note(path: &str) {
    let mut file = match File::create(path) {
        Ok(file) => file,
        Err(error) => match error.kind() {
            ErrorKind::PermissionDenied => {
                println!("No permission to write {}", path);
                return;
            }
            _ => {
                println!("Error creating file: {}", error);
                return;
            }
        },
    };

    match file.write_all(b"Hello from Rust\n") {
        Ok(()) => println!("Saved {}", path),
        Err(error) => println!("Error writing file: {}", error),
    }
}

fn main() {
    write_note("note.txt");
    let file = File::open("non_existent_file.txt");
    //let file = File::open("note.txt");
    let file = match file {
        Ok(file) => file,
        Err(error) => {
            match error.kind() {
                std::io::ErrorKind::NotFound => {
                    panic!("File not found: {}", error)
                }
                std::io::ErrorKind::PermissionDenied => {
                        panic!("Permission denied: {}", error)
                }
                _ => {
                    panic!("Error opening file: {}", error)
                }
            }
        }
    };
    
    let reader = BufReader::new(file);
    for line in reader.lines() {
        match line {
            Ok(line) => println!("{}", line),
            Err(error) => {
                panic!("Error reading line: {}", error)
            }
        }
    }
}
