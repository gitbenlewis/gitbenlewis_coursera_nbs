//! Format messages for terminal output.

use crate::config::LogLevel;

/// Returns an error message formatted in red.
///
/// # Examples
///
/// ```
/// use cli_utils::messages::error;
///
/// assert_eq!(
///     error("missing file"),
///     "\x1b[31mERROR: missing file\x1b[0m"
/// );
/// ```
pub fn error(text: &str) -> String {
    crate::colors::red(&format!("ERROR: {text}"))
}
/// Returns a warning message formatted in bold.
/// # Examples
/// ```
/// use cli_utils::messages::warning;
/// assert_eq!(
///     warning("low disk space"),
///     "\x1b[1mWARNING: low disk space\x1b[0m"
/// );
/// ```
pub fn warning(text: &str) -> String {
    crate::colors::bold(&format!("WARNING: {text}"))
}
/// Returns an info message formatted in green.
/// # Examples
/// ```
/// use cli_utils::messages::info;
/// assert_eq!(
///     info("operation started"),
///     "\x1b[32mINFO: operation started\x1b[0m"
/// );
/// ```
pub fn info(text: &str) -> String {
    crate::colors::green(&format!("INFO: {text}"))
}
/// Returns a debug message formatted in blue.
/// # Examples
/// ```
/// use cli_utils::messages::debug;
/// assert_eq!(
///     debug("variable x = 42"),
///     "\x1b[34mDEBUG: variable x = 42\x1b[0m"
/// );
/// 
/// ```
pub fn debug(text: &str) -> String {
    crate::colors::blue(&format!("DEBUG: {text}"))
}
/// Returns a success message formatted in green.
/// 
/// # Examples
/// ```
/// use cli_utils::messages::success;
/// assert_eq!(
///     success("operation completed"),
///     "\x1b[32mSUCCESS: operation completed\x1b[0m"
/// );
/// ```
pub fn success(text: &str) -> String {
    crate::colors::green(&format!("SUCCESS: {text}"))
}

/// A message whose severity can change while its text stays nonblank.
///
/// # Examples
///
/// ```
/// use cli_utils::config::LogLevel;
/// use cli_utils::messages::Message;
///
/// let mut msg = Message::new(
///     LogLevel::Info,
///     "Low disk space"
/// ).unwrap();
///
/// assert_eq!(msg.text(), "Low disk space");
///
/// assert_eq!(
///     msg.render(),
///     "\x1b[32mINFO: Low disk space\x1b[0m"
/// );
///
/// msg.level = LogLevel::Warn;
///
/// assert_eq!(
///     msg.render(),
///     "\x1b[1mWARNING: Low disk space\x1b[0m"
/// );
///
/// assert!(Message::new(LogLevel::Info, "   ").is_err());
/// ```
///
/// # Field visibility
///
/// The message text cannot be changed directly by external callers.
///
/// ```compile_fail
/// use cli_utils::config::LogLevel;
/// use cli_utils::messages::Message;
///
/// let mut msg = Message::new(
///     LogLevel::Info,
///     "Ready"
/// ).unwrap();
///
/// msg.text = String::new();
/// ```
pub struct Message {
    /// The severity used when rendering the message.
    pub level: LogLevel,

    text: String,
}

impl Message {
    /// Creates a message.
    ///
    /// Returns an error for empty or whitespace-only text.
    pub fn new(
        level: LogLevel,
        text: &str,
    ) -> Result<Self, &'static str> {
        if text.trim().is_empty() {
            return Err("message cannot be blank");
        }

        Ok(Self {
            level,
            text: text.to_owned(),
        })
    }

    /// Borrows the original text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Formats the message using its current severity.
    pub fn render(&self) -> String {
        match self.level {
            LogLevel::Debug => debug(&self.text),
            LogLevel::Info => info(&self.text),
            LogLevel::Warn => warning(&self.text),
            LogLevel::Error => error(&self.text),
        }
    }

    pub fn set_text(
        &mut self,
        text: &str,
    ) -> Result<(), &'static str> {
        // Your implementation
        if text.trim().is_empty() {
            return Err("message cannot be blank");
        }
        self.text = text.to_owned();
        Ok(())
    }
}