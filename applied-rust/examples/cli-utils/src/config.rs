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
/// assert!(!config.is_enabled());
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
/// let mut config = Logging::new();
///
/// config.set_enabled(true);
///
/// assert!(config.is_enabled());
/// assert_eq!(config.level, LogLevel::Info);
/// assert_eq!(config.destination, LogOutput::Stdout);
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
///
/// # Field visibility
///
/// The enabled field is private. Use the public setter
/// to change the logging status.
///
/// ```compile_fail,E0616
/// use cli_utils::config::Logging;
///
/// let mut config = Logging::new();
///
/// config.enabled = true;
/// ```
pub struct Logging {
    enabled: bool,
    pub level: LogLevel,
    pub destination: LogOutput,   
}

impl Logging {
    /// The initial severity for a new logging configuration.
    ///
    /// # Examples
    ///
    /// ```
    /// use cli_utils::config::{Logging, LogLevel};
    ///
    /// assert_eq!(Logging::DEFAULT_LEVEL, LogLevel::Info);
    /// assert_eq!(Logging::new().level, Logging::DEFAULT_LEVEL);
    /// ```
    pub const DEFAULT_LEVEL: LogLevel = LogLevel::Info;

    const DEFAULT_ENABLED: bool = false;
    /// Returns whether logging is enabled.
    /// 
    /// # Examples:
    /// ```
    /// use cli_utils::config::Logging;
    /// let config = Logging::new();
    ///assert!(!config.is_enabled());
    /// ```
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }
    /// Enables or disables logging.
    /// # Examples:
    /// ```
    /// use cli_utils::config::Logging;
    /// let mut config = Logging::new();
    /// config.set_enabled(true);
    /// assert_eq!(config.is_enabled(), true);
    /// ```
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
    /// Creates a new instance of the Logging struct with default values.
    /// 
    /// Logging is disabled by default, the log level is set to Info, and the log output is set to Stdout.
    /// 
    /// # Examples:
    /// ```
    /// use cli_utils::config::{Logging, LogLevel, LogOutput};
    /// let config = Logging::new();
    /// assert!(!config.is_enabled());
    /// assert_eq!(config.level, LogLevel::Info);
    /// assert_eq!(config.destination, LogOutput::Stdout);
    /// ```
    pub fn new() -> Self {
        Self {
            enabled: Self::DEFAULT_ENABLED,
            level: Self::DEFAULT_LEVEL,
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
/// assert!(!config.is_enabled());
/// assert_eq!(config.level, LogLevel::Info);
/// assert_eq!(config.destination, LogOutput::Stdout);
/// assert!(!config.is_enabled());
/// ``` 
impl Default for Logging {
    fn default() -> Self {
        Self::new()
    }
}