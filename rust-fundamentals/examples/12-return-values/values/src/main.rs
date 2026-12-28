
fn split_string(s: String, delimiter: char, field: usize) -> String {
    let parts: Vec<&str> = s.split(delimiter).collect();
    // This will not compile!
    let result  = parts.get(field);
    //result.expect("Field index out of bounds").to_string()
    match result {
        Some(value) => value.to_string(),
        None => panic!("Field index out of bounds"),
    }
}

fn main() {
    let chunk = split_string("hello,world".to_string(), ',', 1);
    println!("Split string: {}", chunk);
}
