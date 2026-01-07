//! TIT Config - Configuration management
//!
//! Handles loading, validation, and management of TIT configuration.

#![warn(missing_docs)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Main TIT configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// General settings.
    #[serde(default)]
    pub general: GeneralConfig,

    /// Agent settings.
    #[serde(default)]
    pub agents: AgentsConfig,

    /// Cache settings.
    #[serde(default)]
    pub cache: CacheConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            general: GeneralConfig::default(),
            agents: AgentsConfig::default(),
            cache: CacheConfig::default(),
        }
    }
}

/// General configuration settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    /// Project name.
    pub name: Option<String>,

    /// Log level.
    #[serde(default = "default_log_level")]
    pub log_level: String,

    /// Data directory.
    #[serde(default = "default_data_dir")]
    pub data_dir: PathBuf,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            name: None,
            log_level: default_log_level(),
            data_dir: default_data_dir(),
        }
    }
}

fn default_log_level() -> String {
    "info".to_string()
}

fn default_data_dir() -> PathBuf {
    PathBuf::from(".tit")
}

/// Agent configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentsConfig {
    /// Default agent to use.
    #[serde(default = "default_agent")]
    pub default_agent: String,

    /// Default timeout in seconds.
    #[serde(default = "default_timeout")]
    pub default_timeout_secs: u64,
}

impl Default for AgentsConfig {
    fn default() -> Self {
        Self {
            default_agent: default_agent(),
            default_timeout_secs: default_timeout(),
        }
    }
}

fn default_agent() -> String {
    "claude_code".to_string()
}

fn default_timeout() -> u64 {
    300
}

/// Cache configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheConfig {
    /// Database path.
    #[serde(default = "default_db_path")]
    pub db_path: PathBuf,

    /// Maximum cache size in MB.
    #[serde(default = "default_max_size")]
    pub max_size_mb: u64,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            db_path: default_db_path(),
            max_size_mb: default_max_size(),
        }
    }
}

fn default_db_path() -> PathBuf {
    PathBuf::from(".tit/cache.db")
}

fn default_max_size() -> u64 {
    500
}

impl Config {
    /// Load configuration from the default location.
    ///
    /// # Errors
    ///
    /// Returns an error if the configuration file cannot be read or parsed.
    pub fn load() -> Result<Self, ConfigError> {
        Self::load_from(PathBuf::from("tit.toml"))
    }

    /// Load configuration from a specific path.
    ///
    /// # Errors
    ///
    /// Returns an error if the configuration file cannot be read or parsed.
    pub fn load_from(path: PathBuf) -> Result<Self, ConfigError> {
        if !path.exists() {
            return Ok(Self::default());
        }

        let content = std::fs::read_to_string(&path).map_err(|e| ConfigError::Io {
            path: path.clone(),
            source: e,
        })?;

        toml::from_str(&content).map_err(|e| ConfigError::Parse {
            path,
            message: e.to_string(),
        })
    }

    /// Save configuration to the default location.
    ///
    /// # Errors
    ///
    /// Returns an error if the configuration file cannot be written.
    pub fn save(&self) -> Result<(), ConfigError> {
        self.save_to(PathBuf::from("tit.toml"))
    }

    /// Save configuration to a specific path.
    ///
    /// # Errors
    ///
    /// Returns an error if the configuration file cannot be written.
    pub fn save_to(&self, path: PathBuf) -> Result<(), ConfigError> {
        let content = toml::to_string_pretty(self).map_err(|e| ConfigError::Serialize {
            message: e.to_string(),
        })?;

        std::fs::write(&path, content).map_err(|e| ConfigError::Io { path, source: e })
    }
}

/// Configuration errors.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// IO error reading/writing config.
    #[error("Failed to read/write config at {path}: {source}")]
    Io {
        /// Path to the config file.
        path: PathBuf,
        /// Underlying IO error.
        #[source]
        source: std::io::Error,
    },

    /// Parse error.
    #[error("Failed to parse config at {path}: {message}")]
    Parse {
        /// Path to the config file.
        path: PathBuf,
        /// Parse error message.
        message: String,
    },

    /// Serialization error.
    #[error("Failed to serialize config: {message}")]
    Serialize {
        /// Error message.
        message: String,
    },
}
