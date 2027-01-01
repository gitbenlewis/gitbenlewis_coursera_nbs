//! Format messages for terminal output.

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