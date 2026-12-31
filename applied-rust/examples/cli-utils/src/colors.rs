//! Colorized output utilities for the terminal using ANSI escape codes.
//! # Examples:
//! ```
//! use cli_utils::colors::*;
//! println!("{}{}{}", red("Red"), green("Green"), blue("Blue"));
//! ```

/// Returns a string with the ANSI escape code for red.
/// # Examples:
/// ```
/// use cli_utils::colors::*;
/// println!("{}", red("Red"));
/// ```
pub fn red(s: &str) -> String {
    format!("\x1b[31m{}\x1b[0m", s)
}

/// Returns a string with the ANSI escape code for green.
/// # Examples:
/// ```
/// use cli_utils::colors::*;
/// println!("{}", green("Green"));
/// 
/// let result = green("Hello, Ben!");
/// 
/// assert_eq!(result, "\x1b[32mHello, Ben!\x1b[0m");
/// ```
pub fn green(s: &str) -> String {
    format!("\x1b[32m{}\x1b[0m", s)
}

/// Returns a string with the ANSI escape code for blue.
/// # Examples:
/// ```
/// use cli_utils::colors::*;
/// println!("{}", blue("Blue"));
/// 
/// let result = blue("Hello, Ben!");
/// 
/// assert_eq!(result, "\x1b[34mHello, Ben!\x1b[0m");
/// ```
pub fn blue(s: &str) -> String {
    format!("\x1b[34m{}\x1b[0m", s)
}

/// Returns a string with the ANSI escape code for bold.
/// # Examples:
/// ```
/// use cli_utils::colors::*;
/// println!("{}", bold("Bold"));
/// 
/// let result = bold("Hello, Ben!");
/// 
/// assert_eq!(result, "\x1b[1mHello, Ben!\x1b[0m");
/// ```
pub fn bold(s: &str) -> String {
    format!("\x1b[1m{}\x1b[0m", s)
}

/// Returns a string with the ANSI escape code for reset.
/// # Examples:
/// ```
/// use cli_utils::colors::*;
/// println!("{}", reset("Reset"));
/// 
/// let result = reset("Hello, Ben!");
/// 
/// assert_eq!(result, "\x1b[0mHello, Ben!\x1b[0m");
/// ```
pub fn reset(s: &str) -> String {
    format!("\x1b[0m{}\x1b[0m", s)
}

/// An enum representing the different colors that can be used for colorized output.
/// # Examples:
/// ```
/// use cli_utils::colors::*;
/// let color = Color::Red;
/// 
/// let color_string = ColorString {
///     color,
///     string: String::from("Hello, Ben!"),
///     colorized: String::new(),
/// };  
/// 
/// assert_eq!(color_string.color, Color::Red);
/// ```
#[derive(Debug, PartialEq)]
pub enum Color{
    /// An enum variant representing the color red.
    Red,
    /// An enum variant representing the color green.
    Green,
    /// An enum variant representing the color blue.
    Blue,
    /// An enum variant representing the color bold.
    Bold,
}

/// A struct representing a string with a color and its colorized version.
/// # Examples:
/// ```
/// use cli_utils::colors::*;
/// let color_string = ColorString {
///     color: Color::Red,
///     string: String::from("Hello, Ben!"),
///     colorized: String::new(),
/// };
/// 
/// assert_eq!(color_string.color, Color::Red);
/// assert_eq!(color_string.string, "Hello, Ben!");
/// assert_eq!(color_string.colorized, "");
/// ```
pub struct ColorString {
    /// A field representing the color of the string.
    pub color: Color,
    /// A field representing the string to be colorized.
    pub string: String,
    /// A field representing the colorized version of the string.
    pub colorized: String
}

/// An implementation of the ColorString struct.
/// # Examples:
/// ```
/// use cli_utils::colors::*;
/// let mut color_string = ColorString {
///     color: Color::Red,
///     string: String::from("Hello, Ben!"),
///     colorized: String::new(),
/// };
/// color_string.paint();
/// assert_eq!(color_string.colorized, "\x1b[31mHello, Ben!\x1b[0m");
/// color_string.reset();
/// assert_eq!(color_string.colorized, "\x1b[0mHello, Ben!\x1b[0m");
/// ```
impl ColorString {
    /// create a new ColorString struct with the given color and string
    /// # Examples:
    /// ```
    /// use cli_utils::colors::*;
    /// let color_string = ColorString::new(Color::Red, "Hello, Ben!");
    /// assert_eq!(color_string.color, Color::Red);
    /// assert_eq!(color_string.string, "Hello, Ben!");
    /// assert_eq!(color_string.colorized, "");
    /// ```
    pub fn new(color: Color, string: &str) -> Self {
        Self {
            color,
            string: String::from(string),
            colorized: String::new(),
        }
    }
    /// create a method that will use the string and color fields to create a colorized string and assign it to the colorized field
    /// # Examples:
    /// ```
    /// use cli_utils::colors::*;
    /// let mut color_string = ColorString {
    ///     color: Color::Red,
    ///     string: String::from("Hello, Ben!"),
    ///     colorized: String::new(),
    /// };
    /// color_string.paint();
    /// assert_eq!(color_string.colorized, "\x1b[31mHello, Ben!\x1b[0m");
    /// ```
    pub fn paint(&mut self) {
        match self.color {
            Color::Red => self.colorized = red(&self.string),
            Color::Green => self.colorized = green(&self.string),
            Color::Blue => self.colorized = blue(&self.string),
            Color::Bold => self.colorized = bold(&self.string),
        };
    }
    /// create a method that will use the string field to create a reset string and assign it to the colorized field
    /// # Examples:
    /// ```
    /// use cli_utils::colors::*;
    /// let mut color_string = ColorString {
    ///     color: Color::Red,
    ///     string: String::from("Hello, Ben!"),
    ///     colorized: String::new(),
    /// };
    /// color_string.reset();
    /// assert_eq!(color_string.colorized, "\x1b[0mHello, Ben!\x1b[0m");
    /// ```
    pub fn reset(&mut self) {
        self.colorized = reset(&self.string);
    }

}
