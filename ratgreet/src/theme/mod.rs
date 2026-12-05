//! `theme.toml` types, path resolution, and conversion to UI `Theme`.
#![allow(dead_code)] // Consumed by `settings` and Greeter in Phase 2.

use std::{
    io,
    path::{Path, PathBuf},
};

use ratatui::style::Color;
use serde::{Deserialize, Serialize};

use ratgreet_tui_ui::tokens::{
    color,
    palette::{Palette, Role},
};

#[cfg(test)]
mod tests;

/// The theme file (`theme.toml`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ThemeFile {
    /// `[colors]`.
    #[serde(default)]
    pub colors: ThemeColors,
    /// `[ui]`.
    #[serde(default)]
    pub ui: ThemeUi,
}

/// Layout, banner, and clock (visual presentation — lives in `theme.toml`, not `config.toml`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeUi {
    /// The panels' width.
    #[serde(default = "default_width")]
    pub width: u16,
    /// Cells between the screen's edge and the bars.
    #[serde(default)]
    pub window_padding: u16,
    /// Cells between a panel's border and its content.
    #[serde(default = "default_container_padding")]
    pub container_padding: u16,
    /// Rows between the user name and the prompt.
    #[serde(default = "default_prompt_padding")]
    pub prompt_padding: u16,
    /// How the greeting is aligned.
    #[serde(default)]
    pub greet_align: GreetAlign,
    /// Whether the time line shows.
    #[serde(default)]
    pub show_time: bool,
    /// Its `strftime` format, else the default.
    pub time_format: Option<String>,
    /// Show `/etc/issue` as the greeting.
    #[serde(default)]
    pub issue: bool,
    /// The greeting.
    pub greeting: Option<String>,
}

/// How the greeting is aligned.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GreetAlign {
    /// Left.
    Left,
    /// Centered.
    #[default]
    Center,
    /// Right.
    Right,
}

fn default_width() -> u16 {
    80
}

fn default_container_padding() -> u16 {
    1
}

fn default_prompt_padding() -> u16 {
    1
}

impl Default for ThemeUi {
    fn default() -> Self {
        Self {
            width: default_width(),
            window_padding: 0,
            container_padding: default_container_padding(),
            prompt_padding: default_prompt_padding(),
            greet_align: GreetAlign::default(),
            show_time: false,
            time_format: None,
            issue: false,
            greeting: None,
        }
    }
}

/// `[colors]`: a color name or `#RRGGBB` for each role; unset roles keep the terminal's.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ThemeColors {
    /// The panels' background.
    pub container: Option<String>,
    /// The time line (default: `text`).
    pub time: Option<String>,
    /// Plain text.
    pub text: Option<String>,
    /// The panels' borders.
    pub border: Option<String>,
    /// The panels' titles (default: `border`).
    pub title: Option<String>,
    /// The greeting (default: `text`).
    pub greet: Option<String>,
    /// The prompts.
    pub prompt: Option<String>,
    /// What is typed.
    pub input: Option<String>,
    /// The status bar's actions.
    pub action: Option<String>,
    /// The status bar's keys (default: `action`).
    pub button: Option<String>,
}

/// Why the theme can't be used.
#[derive(Debug, thiserror::Error)]
pub enum ThemeError {
    /// There is no file at `path`.
    #[error("theme not found at {path}")]
    NotFound {
        /// The path looked at.
        path: PathBuf,
    },

    /// It can't be read.
    #[error("IO: {0}")]
    Io(#[from] io::Error),

    /// It is not valid TOML for a theme.
    #[error("TOML deserialize: {0}")]
    TomlDeserialize(#[from] toml::de::Error),

    /// The color `name` is set to `value`, which is not a color.
    #[error("invalid color '{name}': {value}")]
    InvalidColor {
        /// The role.
        name: String,
        /// What it was set to.
        value: String,
    },

    /// Values that can't go together.
    #[error("{0}")]
    Validation(String),
}

/// `/etc/ratgreet/theme.toml`.
pub fn system_path() -> PathBuf {
    PathBuf::from("/etc/ratgreet/theme.toml")
}

/// `theme.toml` in the user's ratgreet config directory.
pub fn user_path() -> PathBuf {
    theme_base_dir().join("theme.toml")
}

fn theme_base_dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from("/"))
        .join("ratgreet")
}

/// The theme files read, in order: `override_path` alone, else the system's then the user's.
pub fn resolved_paths(override_path: Option<&Path>) -> Vec<PathBuf> {
    if let Some(path) = override_path {
        return vec![path.to_path_buf()];
    }

    vec![system_path(), user_path()]
}

/// The theme at `path`.
///
/// # Errors
///
/// When it is missing, unreadable or invalid.
pub fn load(path: &Path) -> Result<ThemeFile, ThemeError> {
    let content = std::fs::read_to_string(path).map_err(|e| {
        if e.kind() == io::ErrorKind::NotFound {
            ThemeError::NotFound {
                path: path.to_path_buf(),
            }
        } else {
            ThemeError::Io(e)
        }
    })?;
    parse(&content)
}

/// The theme at `path`, `None` when there is none.
///
/// # Errors
///
/// When it is unreadable or invalid.
pub fn load_if_exists(path: &Path) -> Result<Option<ThemeFile>, ThemeError> {
    match load(path) {
        Ok(theme) => Ok(Some(theme)),
        Err(ThemeError::NotFound { .. }) => Ok(None),
        Err(err) => Err(err),
    }
}

/// Merges theme file(s) over built-in defaults.
///
/// Missing, unreadable, invalid, or empty files are skipped; the result is
/// always a valid [`ThemeFile`] (built-in defaults at minimum).
pub fn load_layered(override_path: Option<&Path>) -> ThemeFile {
    load_layered_reporting(override_path, &mut Vec::new())
}

/// [`load_layered`], also collecting what went wrong (skipped files, unknown
/// keys) in `warnings`: they are read before logging is set up.
pub fn load_layered_reporting(
    override_path: Option<&Path>,
    warnings: &mut Vec<String>,
) -> ThemeFile {
    let Ok(mut value) = theme_as_value(&ThemeFile::default()) else {
        warnings.push("failed to serialize default theme; using struct defaults".into());
        return ThemeFile::default();
    };

    let paths: Vec<PathBuf> = match override_path {
        Some(path) => vec![path.to_path_buf()],
        None => vec![system_path(), user_path()],
    };

    for path in paths {
        merge_theme_layer(&mut value, &path, warnings);
    }

    match value_from_toml(value) {
        Ok(theme) => theme,
        Err(err) => {
            warnings.push(format!(
                "merged theme is invalid ({err}); using built-in defaults"
            ));
            ThemeFile::default()
        }
    }
}

fn merge_theme_layer(base: &mut toml::Value, path: &Path, warnings: &mut Vec<String>) {
    let layer = match std::fs::read_to_string(path) {
        Ok(content) => crate::config::parse_toml::<ThemeFile>(&content)
            .map_err(ThemeError::Validation)
            .and_then(|(layer, unknown)| {
                layer.validate()?;
                for key in unknown {
                    warnings.push(format!("{}: unknown key `{key}`", path.display()));
                }
                theme_as_value(&layer)
            }),
        Err(err) if err.kind() == io::ErrorKind::NotFound => return,
        Err(err) => Err(ThemeError::Io(err)),
    };
    match layer {
        Ok(overlay) => merge_toml(base, overlay),
        Err(err) => warnings.push(format!("{}: ignored: {err}", path.display())),
    }
}

fn theme_as_value(theme: &ThemeFile) -> Result<toml::Value, ThemeError> {
    let serialized = toml::to_string(theme).map_err(|e| ThemeError::InvalidColor {
        name: "serialize".into(),
        value: e.to_string(),
    })?;
    toml::from_str(&serialized).map_err(ThemeError::TomlDeserialize)
}

fn value_from_toml(value: toml::Value) -> Result<ThemeFile, ThemeError> {
    let serialized = toml::to_string(&value).map_err(|e| ThemeError::InvalidColor {
        name: "serialize".into(),
        value: e.to_string(),
    })?;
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

/// The theme in `s`.
///
/// # Errors
///
/// When it is not a valid theme.
pub fn parse(s: &str) -> Result<ThemeFile, ThemeError> {
    let theme: ThemeFile = toml::from_str(s)?;
    theme.validate()?;
    Ok(theme)
}

impl ThemeFile {
    /// Checks what TOML can't.
    ///
    /// # Errors
    ///
    /// [`ThemeError::Validation`] or [`ThemeError::InvalidColor`].
    pub fn validate(&self) -> Result<(), ThemeError> {
        if self.ui.issue && self.ui.greeting.is_some() {
            return Err(ThemeError::Validation(
                "only one of [ui].issue and [ui].greeting may be set".into(),
            ));
        }

        if let Some(format) = &self.ui.time_format
            && jiff::fmt::strtime::format(format.as_str(), &jiff::ZonedDateTime::now()).is_err()
        {
            return Err(ThemeError::Validation(
                "invalid strftime format in [ui].time_format".into(),
            ));
        }

        let fields = [
            ("container", &self.colors.container),
            ("time", &self.colors.time),
            ("text", &self.colors.text),
            ("border", &self.colors.border),
            ("title", &self.colors.title),
            ("greet", &self.colors.greet),
            ("prompt", &self.colors.prompt),
            ("input", &self.colors.input),
            ("action", &self.colors.action),
            ("button", &self.colors.button),
        ];

        for (name, value) in fields {
            if let Some(value) = value {
                parse_color(name, value)?;
            }
        }

        Ok(())
    }

    /// The [`Palette`] of the colors set.
    ///
    /// # Errors
    ///
    /// [`ThemeError::InvalidColor`] for a color that doesn't parse.
    pub fn to_palette(&self) -> Result<Palette, ThemeError> {
        let mut colors = vec![];

        for (role, key, value) in [
            (Role::Container, "container", &self.colors.container),
            (Role::Time, "time", &self.colors.time),
            (Role::Text, "text", &self.colors.text),
            (Role::Border, "border", &self.colors.border),
            (Role::Title, "title", &self.colors.title),
            (Role::Greet, "greet", &self.colors.greet),
            (Role::Prompt, "prompt", &self.colors.prompt),
            (Role::Input, "input", &self.colors.input),
            (Role::Action, "action", &self.colors.action),
            (Role::Button, "button", &self.colors.button),
        ] {
            if let Some(value) = value {
                colors.push((role, parse_color(key, value)?));
            }
        }

        Ok(Palette::new(&colors))
    }
}

fn parse_color(name: &str, value: &str) -> Result<Color, ThemeError> {
    color::parse(value).map_err(|_| ThemeError::InvalidColor {
        name: name.to_string(),
        value: value.to_string(),
    })
}
