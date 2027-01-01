//! This module contains the configuration options for the application.
//! # Examples:
//! ```
//! use cli_utils::config::Logging;
//! let config = Logging::new();
//! ```
//! 
#[derive(Debug, PartialEq)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}
/// Selects where log messages go.
///
/// # Examples
///
/// ```
/// use cli_utils::config::{Logging, LogOutput};
///
/// let mut config = Logging::default();
///
/// config.destination = LogOutput::File(
///     String::from("analysis.log")
/// );
///
/// match &config.destination {
///     LogOutput::File(path) => {
///         assert_eq!(path, "analysis.log");
///     }
///     _ => panic!("Expected a file destination"),
/// }
///
/// assert!(!config.enabled);
/// ```
///
/// # Default destination
///
/// ```ignore
/// use cli_utils::config::{Logging, LogOutput};
///
/// let config = Logging::default();
///
/// assert_eq!(config.destination, LogOutput::Stdout);
/// ```
#[derive(Debug, PartialEq)]
pub enum LogOutput {
    Stdout,
    Stderr,
    File(String),
}

/// This struct contains configuration options for the application.
/// # Examples:
/// ```
/// use cli_utils::config::{Logging, LogLevel, LogOutput};
/// let config = Logging::new();
/// ```
/// 
/// Creating a new instance of the Logging struct:
/// ```
/// use cli_utils::config::{Logging, LogLevel, LogOutput};
/// let config = Logging{ enabled: true, level: LogLevel::Info, destination: LogOutput::Stdout };
/// ```
///
/// Configuring logging to write to a file.
///
/// ```
/// use cli_utils::config::{Logging, LogOutput};
///
/// let mut config = Logging::default();
///
/// config.destination = LogOutput::File(
///     String::from("analysis.log")
/// );
///
/// assert_eq!(
///     config.destination,
///     LogOutput::File(String::from("analysis.log"))
/// );
/// ```

pub struct Logging {
    pub enabled: bool,
    pub level: LogLevel,
    pub destination: LogOutput,   
}

impl Logging {
    /// Creates a new instance of the Logging struct with default values.
    /// 
    /// Logging is disabled by default, the log level is set to Info, and the log output is set to Stdout.
    /// 
    /// # Examples:
    /// ```
    /// use cli_utils::config::{Logging, LogLevel, LogOutput};
    /// let config = Logging::new();
    /// assert_eq!(config.enabled, false);
    /// assert_eq!(config.level, LogLevel::Info);
    /// assert_eq!(config.destination, LogOutput::Stdout);
    /// ```
    pub fn new() -> Self {
        Self {
            enabled: false,
            level: LogLevel::Info,
            destination: LogOutput::Stdout,
        }
    }
}

/// Implements the Default trait for the Logging struct, allowing it to be created with default values.
/// 
/// # Examples:
/// ```
/// use cli_utils::config::{Logging, LogLevel, LogOutput};
/// let config = Logging::default();
/// assert_eq!(config.enabled, false);
/// assert_eq!(config.level, LogLevel::Info);
/// assert_eq!(config.destination, LogOutput::Stdout);
/// ``` 
impl Default for Logging {
    fn default() -> Self {
        Self::new()
    }
}