use std::io;

fn sum(numbers: &[i32]) -> i32 {
    let mut result = 0;
    for number in numbers {
        result += number;
    }
    result
}

fn average(numbers: &[i32]) -> f64 {
      let mut result = 0;
      for number in numbers {
          result += number;
      }
      result as f64 / numbers.len() as f64
}
fn main() {
    let mut input = String::new();
    println!("Enter the number of elements:");
    io::stdin().read_line(&mut input).expect("Failed to read input");
    let n: usize = input.trim().parse().expect("Please enter a valid number");
    let mut numbers: Vec<i32> = Vec::new();
    for i in 0..n {
        input.clear();
        println!("Enter number {}:", i + 1);
        io::stdin().read_line(&mut input).expect("Failed to read input");
        let number: i32 = input.trim().parse().expect("Please enter a valid number");
        numbers.push(number);
    }

    // There are no variadic arguments in Rust
    let result = sum(&numbers);
    println!("The sum is {}", result);
    println!("The average is {}", average(&numbers));
}
