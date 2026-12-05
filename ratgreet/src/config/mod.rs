//! `config.toml` types, path resolution, and validation.

use std::{
    io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

#[cfg(test)]
mod tests;

/// Where `--debug` logs by default: a directory only the greeter user can
/// write (`dist/tmpfiles.conf` creates it), not world-writable `/tmp`.
pub const DEFAULT_LOG_FILE: &str = "/var/log/ratgreet/ratgreet.log";
/// The command X11 sessions start through by default.
pub const DEFAULT_XSESSION_WRAPPER: &str = "startx /usr/bin/env";
/// The default mask character for secrets.
pub const DEFAULT_ASTERISKS_CHAR: &str = "*";

/// The config file (`config.toml`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// `[logging]`.
    #[serde(default)]
    pub logging: Logging,
    /// `[session]`.
    #[serde(default)]
    pub session: Session,
    /// `[secrets]`.
    #[serde(default)]
    pub secrets: Secrets,
    /// `[keybindings]`.
    #[serde(default)]
    pub keybindings: Keybindings,
    /// `[power]`.
    #[serde(default)]
    pub power: Power,
}

/// `[logging]`: how much is logged, and where.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Logging {
    /// The least severe level logged.
    #[serde(default = "default_log_level")]
    pub level: LogLevel,
    /// The log file, else the default.
    pub file: Option<String>,
}

/// A log level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    /// Everything.
    Trace,
    /// Debugging and up.
    Debug,
    /// Information and up.
    #[default]
    Info,
    /// Warnings and errors.
    Warn,
    /// Errors only.
    Error,
}

/// `[session]`: what starts on login, and where sessions are found.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    /// The command started by default.
    pub cmd: Option<String>,
    /// `NAME=value` pairs set for the default command.
    #[serde(default)]
    pub env: Vec<String>,
    /// Where Wayland session files are looked for.
    #[serde(default = "default_wayland_dirs")]
    pub wayland_dirs: Vec<PathBuf>,
    /// Where X11 session files are looked for.
    #[serde(default = "default_x11_dirs")]
    pub x11_dirs: Vec<PathBuf>,
    /// A command non-X11 sessions start through.
    pub session_wrapper: Option<String>,
    /// The command X11 sessions start through.
    #[serde(default = "default_xsession_wrapper")]
    pub xsession_wrapper: String,
    /// Start X11 sessions without a wrapper.
    #[serde(default)]
    pub no_xsession_wrapper: bool,
}

/// How secrets show while typed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SecretDisplayMode {
    /// Do not show typed password characters.
    Hidden,
    /// Show the password as entered.
    Plain,
    /// Mask each character with `mask_char`.
    #[default]
    Masked,
}

/// `[secrets]`: how secrets show.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Secrets {
    /// How they show.
    #[serde(default)]
    pub display: SecretDisplayMode,
    /// The mask character, when masked.
    #[serde(default = "default_mask_char")]
    pub mask_char: String,
}

impl Default for Secrets {
    fn default() -> Self {
        Self {
            display: SecretDisplayMode::default(),
            mask_char: default_mask_char(),
        }
    }
}

/// `[keybindings]`: the function keys (`1` for F1) that open each panel.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Keybindings {
    /// The command editor.
    #[serde(default = "default_kb_command")]
    pub command: u8,
    /// The sessions menu.
    #[serde(default = "default_kb_sessions")]
    pub sessions: u8,
    /// The power menu.
    #[serde(default = "default_kb_power")]
    pub power: u8,
}

/// `[power]`: the power commands.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Power {
    /// The shutdown command, else the default.
    pub shutdown: Option<String>,
    /// The reboot command, else the default.
    pub reboot: Option<String>,
    /// Run them without `setsid`.
    #[serde(default)]
    pub no_setsid: bool,
}

fn default_log_level() -> LogLevel {
    LogLevel::Info
}

fn default_wayland_dirs() -> Vec<PathBuf> {
    vec![PathBuf::from("/usr/share/wayland-sessions")]
}

fn default_x11_dirs() -> Vec<PathBuf> {
    vec![PathBuf::from("/usr/share/xsessions")]
}

fn default_xsession_wrapper() -> String {
    DEFAULT_XSESSION_WRAPPER.to_string()
}

fn default_mask_char() -> String {
    DEFAULT_ASTERISKS_CHAR.to_string()
}

fn default_kb_command() -> u8 {
    2
}

fn default_kb_sessions() -> u8 {
    3
}

fn default_kb_power() -> u8 {
    12
}

/// Why the config can't be used.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// There is no file at `path`.
    #[error("config not found at {path}")]
    NotFound {
        /// The path looked at.
        path: PathBuf,
    },

    /// It can't be read.
    #[error("IO: {0}")]
    Io(#[from] io::Error),

    /// It is not valid TOML for a config.
    #[error("TOML deserialize: {0}")]
    TomlDeserialize(#[from] toml::de::Error),

    /// A value is out of range.
    #[error("{0}")]
    Validation(String),
}

/// Packager path: `/etc/ratgreet/config.toml`.
pub fn system_path() -> PathBuf {
    PathBuf::from("/etc/ratgreet/config.toml")
}

/// User path: `$XDG_CONFIG_HOME/ratgreet/config.toml` (fallback `~/.config/...`).
pub fn user_path() -> PathBuf {
    config_base_dir().join("config.toml")
}

fn config_base_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from("/"))
        .join("ratgreet")
}

/// Returns the explicit override path, or the standard search order (system then user).
pub fn resolved_paths(override_path: Option<&Path>) -> Vec<PathBuf> {
    if let Some(path) = override_path {
        return vec![path.to_path_buf()];
    }

    vec![system_path(), user_path()]
}

/// Loads config from `path` (error if missing).
pub fn load(path: &Path) -> Result<Config, ConfigError> {
    let content = std::fs::read_to_string(path).map_err(|e| {
        if e.kind() == io::ErrorKind::NotFound {
            ConfigError::NotFound {
                path: path.to_path_buf(),
            }
        } else {
            ConfigError::Io(e)
        }
    })?;
    parse(&content)
}

/// Loads config when the file exists; returns `None` if not found.
pub fn load_if_exists(path: &Path) -> Result<Option<Config>, ConfigError> {
    match load(path) {
        Ok(config) => Ok(Some(config)),
        Err(ConfigError::NotFound { .. }) => Ok(None),
        Err(err) => Err(err),
    }
}

/// Merges config file(s) over built-in defaults.
///
/// Missing, unreadable, invalid, or empty files are skipped; the result is
/// always a valid [`Config`] (built-in defaults at minimum).
pub fn load_layered(override_path: Option<&Path>) -> Config {
    load_layered_reporting(override_path, &mut Vec::new())
}

/// [`load_layered`], also collecting what went wrong (skipped files, unknown
/// keys) in `warnings`: they are read before logging is set up.
pub fn load_layered_reporting(override_path: Option<&Path>, warnings: &mut Vec<String>) -> Config {
    let Ok(mut value) = config_as_value(&Config::default()) else {
        warnings.push("failed to serialize default config; using struct defaults".into());
        return Config::default();
    };

    let paths: Vec<PathBuf> = match override_path {
        Some(path) => vec![path.to_path_buf()],
        None => vec![system_path(), user_path()],
    };

    for path in paths {
        merge_config_layer(&mut value, &path, warnings);
    }

    match value_from_toml(value) {
        Ok(config) => config,
        Err(err) => {
            warnings.push(format!(
                "merged config is invalid ({err}); using built-in defaults"
            ));
            Config::default()
        }
    }
}

fn merge_config_layer(base: &mut toml::Value, path: &Path, warnings: &mut Vec<String>) {
    let layer = match std::fs::read_to_string(path) {
        Ok(content) => parse_toml::<Config>(&content)
            .map_err(ConfigError::Validation)
            .and_then(|(layer, unknown)| {
                layer.validate()?;
                for key in unknown {
                    warnings.push(format!("{}: unknown key `{key}`", path.display()));
                }
                config_as_value(&layer)
            }),
        Err(err) if err.kind() == io::ErrorKind::NotFound => return,
        Err(err) => Err(ConfigError::Io(err)),
    };
    match layer {
        Ok(overlay) => merge_toml(base, overlay),
        Err(err) => warnings.push(format!("{}: ignored: {err}", path.display())),
    }
}

/// Deserialize `raw`, returning the keys that were ignored as dotted paths.
pub(crate) fn parse_toml<T: DeserializeOwned>(raw: &str) -> Result<(T, Vec<String>), String> {
    let mut unknown = Vec::new();
    let value = toml::Deserializer::parse(raw)
        .and_then(|de| serde_ignored::deserialize(de, |key| unknown.push(key_path(&key))))
        .map_err(|err| err.to_string().trim_end().to_string())?;
    Ok((value, unknown))
}

fn key_path(path: &serde_ignored::Path<'_>) -> String {
    use serde_ignored::Path;
    match path {
        Path::Root => String::new(),
        Path::Seq { parent, index } => format!("{}[{index}]", key_path(parent)),
        Path::Map { parent, key } => match key_path(parent) {
            p if p.is_empty() => key.clone(),
            p => format!("{p}.{key}"),
        },
        Path::Some { parent }
        | Path::NewtypeStruct { parent }
        | Path::NewtypeVariant { parent } => key_path(parent),
    }
}

fn config_as_value(config: &Config) -> Result<toml::Value, ConfigError> {
    let serialized = toml::to_string(config).map_err(|e| ConfigError::Validation(e.to_string()))?;
    toml::from_str(&serialized).map_err(ConfigError::TomlDeserialize)
}

fn value_from_toml(value: toml::Value) -> Result<Config, ConfigError> {
    let serialized = toml::to_string(&value).map_err(|e| ConfigError::Validation(e.to_string()))?;
    parse(&serialized)
}

fn merge_toml(base: &mut toml::Value, overlay: toml::Value) {
    match (base, overlay) {
        (toml::Value::Table(base), toml::Value::Table(overlay)) => {
            for (key, value) in overlay {
                match base.get_mut(&key) {
                    Some(existing) => merge_toml(existing, value),
                    None => {
                        base.insert(key, value);
                    }
                }
            }
        }
        (base_slot, overlay) => *base_slot = overlay,
    }
}

/// Parses config from a TOML string.
pub fn parse(s: &str) -> Result<Config, ConfigError> {
    let config: Config = toml::from_str(s)?;
    config.validate()?;
    Ok(config)
}

#[allow(clippy::derivable_impls)]
impl Default for Config {
    fn default() -> Self {
        Self {
            logging: Logging::default(),
            session: Session::default(),
            secrets: Secrets::default(),
            keybindings: Keybindings::default(),
            power: Power::default(),
        }
    }
}

impl Default for Session {
    fn default() -> Self {
        Self {
            cmd: None,
            env: Vec::new(),
            wayland_dirs: default_wayland_dirs(),
            x11_dirs: default_x11_dirs(),
            session_wrapper: None,
            xsession_wrapper: default_xsession_wrapper(),
            no_xsession_wrapper: false,
        }
    }
}

impl Default for Keybindings {
    fn default() -> Self {
        Self {
            command: default_kb_command(),
            sessions: default_kb_sessions(),
            power: default_kb_power(),
        }
    }
}

impl Config {
    /// Checks the values TOML can't.
    ///
    /// # Errors
    ///
    /// [`ConfigError::Validation`], naming the value.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.secrets.display == SecretDisplayMode::Masked
            && self.secrets.mask_char.chars().count() != 1
        {
            return Err(ConfigError::Validation(
                "[secrets].mask_char must be exactly one character when display = \"masked\""
                    .into(),
            ));
        }

        let keys = [
            self.keybindings.command,
            self.keybindings.sessions,
            self.keybindings.power,
        ];
        if keys[0] == keys[1] || keys[1] == keys[2] || keys[0] == keys[2] {
            return Err(ConfigError::Validation(
                "[keybindings] command, sessions, and power must be distinct".into(),
            ));
        }

        for key in keys {
            if !(1..=12).contains(&key) {
                return Err(ConfigError::Validation(
                    "[keybindings] values must be between 1 and 12".into(),
                ));
            }
        }

        for env in &self.session.env {
            if !env.contains('=') {
                return Err(ConfigError::Validation(format!(
                    "malformed environment variable in [session].env: '{env}'"
                )));
            }
        }

        Ok(())
    }
}
