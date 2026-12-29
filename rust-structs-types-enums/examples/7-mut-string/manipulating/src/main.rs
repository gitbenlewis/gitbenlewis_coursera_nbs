
fn longest_word(sentence: &str) -> &str {
    let mut longest = "";

    for word in sentence.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }

    longest
}
fn main() {
    let sentence = "the quick brown fox jumps over the lazy dog".to_string();
    // Use slicing to get the first three characters of the sentence
    println!("{}", &sentence[0..=4]);

    // concatenate using format!
    let description = format!("Title: Quick story\n{}", sentence);
    println!("{}", description);

    //iterate over the characters in the sentence
    let mut a_count = 0;
    let mut e_count = 0;
    let mut i_count = 0;
    let mut o_count = 0;
    let mut u_count = 0;
    for c in sentence.chars() {
        match c {
            'a' => a_count += 1,
            'e' => e_count += 1,
            'i' => i_count += 1,
            'o' => o_count += 1,
            'u' => u_count += 1,
            _ => continue,
        }
    }
    println!("a: {a_count}");
    println!("e: {e_count}");
    println!("i: {i_count}");
    println!("o: {o_count}");
    println!("u: {u_count}");
    println!("a: {a_count}, e: {e_count}, i: {i_count}, o: {o_count}, u: {u_count}");

    // Split and collect into a vector
    //let words: Vec<&str> = sentence.split_whitespace().collect();
    let words = sentence.split(' ').collect::<Vec<&str>>();
    println!("{:?}", words);

    let reversed = sentence.chars().rev().collect::<String>();
    println!("{}", reversed);

    let longest = longest_word(&sentence);
    println!("Longest word: {longest}");
}
