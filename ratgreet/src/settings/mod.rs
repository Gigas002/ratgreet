//! Merged runtime settings: CLI overrides > config/theme files > built-in defaults.

use std::path::{Path, PathBuf};

use ratgreet_tui_ui::tokens::palette::Palette;

use crate::{
    config::{self, Config, ConfigError, LogLevel},
    theme::{self, GreetAlign, ThemeError, ThemeFile},
};

#[cfg(test)]
mod tests;

/// CLI overrides parsed by `clap` in `main`.
#[derive(Debug, Default, Clone)]
pub struct CliOverrides {
    /// `--config`: the only config file read.
    pub config: Option<PathBuf>,
    /// `--theme`: the only theme file read.
    pub theme: Option<PathBuf>,
    /// `--debug`.
    pub debug: Option<DebugOverride>,
}

/// What `--debug` asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DebugOverride {
    /// Debug logging to the default file.
    Enabled,
    /// Debug logging to this file.
    LogFile(String),
}

/// Everything the greeter is set to, resolved from the flags, the config and the theme.
#[derive(Clone)]
pub struct Settings {
    /// Logging.
    pub logging: LoggingSettings,
    /// Sessions.
    pub session: SessionSettings,
    /// The layout.
    pub ui: UiSettings,
    /// How secrets show.
    pub secrets: SecretsSettings,
    /// The function keys.
    pub keybindings: KeybindingsSettings,
    /// Power commands.
    pub power: PowerSettings,
    /// The colors.
    pub palette: Palette,
    /// The config file read, if any.
    pub config_path: Option<PathBuf>,
    /// The theme file read, if any.
    pub theme_path: Option<PathBuf>,
    /// Problems found while reading the files (skipped files, unknown keys),
    /// to be logged once logging is set up.
    pub warnings: Vec<String>,
}

/// Logging, resolved.
#[derive(Debug, Clone)]
pub struct LoggingSettings {
    /// The least severe level logged.
    pub level: LogLevel,
    /// The log file.
    pub file: String,
    /// Whether debug logging is on.
    pub debug: bool,
}

/// Sessions, resolved.
#[derive(Debug, Clone)]
pub struct SessionSettings {
    /// The command started by default.
    pub cmd: Option<String>,
    /// `NAME=value` pairs set for it.
    pub env: Vec<String>,
    /// Where Wayland session files are looked for.
    pub wayland_dirs: Vec<PathBuf>,
    /// Where X11 session files are looked for.
    pub x11_dirs: Vec<PathBuf>,
    /// A command non-X11 sessions start through.
    pub session_wrapper: Option<String>,
    /// The command X11 sessions start through, if any.
    pub xsession_wrapper: Option<String>,
    /// Every session directory, with its kind.
    pub session_paths: Vec<(PathBuf, SessionKind)>,
}

/// What kind of sessions a directory holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionKind {
    /// Wayland sessions.
    Wayland,
    /// X11 sessions.
    X11,
}

/// The layout, resolved from the theme.
#[derive(Debug, Clone)]
pub struct UiSettings {
    /// The panels' width.
    pub width: u16,
    /// Cells between the screen's edge and the bars.
    pub window_padding: u16,
    /// Cells between a panel's border and its content.
    pub container_padding: u16,
    /// Rows between the user name and the prompt.
    pub prompt_padding: u16,
    /// How the greeting is aligned.
    pub greet_align: GreetAlign,
    /// Whether the time line shows.
    pub show_time: bool,
    /// Its `strftime` format, else the default.
    pub time_format: Option<String>,
    /// Whether `/etc/issue` is the greeting.
    pub issue: bool,
    /// The greeting.
    pub greeting: Option<String>,
}

/// How secrets show, resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SecretsSettings {
    /// How they show.
    pub display: crate::config::SecretDisplayMode,
    /// The mask character.
    pub mask_char: char,
}

/// The function keys, resolved.
#[derive(Debug, Clone)]
pub struct KeybindingsSettings {
    /// The command editor's.
    pub command: u8,
    /// The sessions menu's.
    pub sessions: u8,
    /// The power menu's.
    pub power: u8,
}

/// Power commands, resolved.
#[derive(Debug, Clone)]
pub struct PowerSettings {
    /// The shutdown command, else the default.
    pub shutdown: Option<String>,
    /// The reboot command, else the default.
    pub reboot: Option<String>,
    /// Whether they run through `setsid`.
    pub setsid: bool,
}

/// Why the settings can't be resolved.
#[derive(Debug, thiserror::Error)]
pub enum SettingsError {
    /// The config's error.
    #[error("{0}")]
    Config(#[from] ConfigError),

    /// The theme's error.
    #[error("{0}")]
    Theme(#[from] ThemeError),
}

impl Settings {
    /// The settings: the flags over the config and theme files over the defaults.
    ///
    /// # Errors
    ///
    /// When a file given or found can't be used.
    pub fn load(cli: &CliOverrides) -> Result<Self, SettingsError> {
        let mut warnings = Vec::new();
        let config = config::load_layered_reporting(cli.config.as_deref(), &mut warnings);
        let theme_file = theme::load_layered_reporting(cli.theme.as_deref(), &mut warnings);
        let palette = theme_file.to_palette().unwrap_or_else(|err| {
            warnings.push(format!(
                "theme conversion failed ({err}); using built-in defaults"
            ));
            theme::ThemeFile::default()
                .to_palette()
                .expect("default theme is always valid")
        });

        let config_path = resolved_config_path(cli.config.as_deref());
        let theme_path = resolved_theme_path(cli.theme.as_deref());

        let mut settings = Self::from_layers(config, theme_file, palette, config_path, theme_path);
        settings.warnings = warnings;
        settings.apply_cli(cli);
        Ok(settings)
    }

    fn from_layers(
        config: Config,
        theme_file: ThemeFile,
        palette: Palette,
        config_path: Option<PathBuf>,
        theme_path: Option<PathBuf>,
    ) -> Self {
        let mut session_paths = Vec::new();
        for dir in &config.session.wayland_dirs {
            session_paths.push((dir.clone(), SessionKind::Wayland));
        }
        for dir in &config.session.x11_dirs {
            session_paths.push((dir.clone(), SessionKind::X11));
        }

        let xsession_wrapper = if config.session.no_xsession_wrapper {
            None
        } else {
            Some(config.session.xsession_wrapper.clone())
        };

        Self {
            logging: LoggingSettings {
                level: config.logging.level,
                file: config
                    .logging
                    .file
                    .unwrap_or_else(|| config::DEFAULT_LOG_FILE.to_string()),
                debug: false,
            },
            session: SessionSettings {
                cmd: config.session.cmd,
                env: config.session.env,
                wayland_dirs: config.session.wayland_dirs,
                x11_dirs: config.session.x11_dirs,
                session_wrapper: config.session.session_wrapper,
                xsession_wrapper,
                session_paths,
            },
            ui: UiSettings {
                width: theme_file.ui.width,
                window_padding: theme_file.ui.window_padding,
                container_padding: theme_file.ui.container_padding,
                prompt_padding: theme_file.ui.prompt_padding,
                greet_align: theme_file.ui.greet_align,
                show_time: theme_file.ui.show_time,
                time_format: theme_file.ui.time_format.clone(),
                issue: theme_file.ui.issue,
                greeting: theme_file.ui.greeting.clone(),
            },
            secrets: SecretsSettings {
                display: config.secrets.display,
                mask_char: config.secrets.mask_char.chars().next().unwrap_or('*'),
            },
            keybindings: KeybindingsSettings {
                command: config.keybindings.command,
                sessions: config.keybindings.sessions,
                power: config.keybindings.power,
            },
            power: PowerSettings {
                shutdown: config.power.shutdown,
                reboot: config.power.reboot,
                setsid: !config.power.no_setsid,
            },
            palette,
            config_path,
            theme_path,
            warnings: Vec::new(),
        }
    }

    fn apply_cli(&mut self, cli: &CliOverrides) {
        if let Some(debug) = &cli.debug {
            self.logging.debug = true;
            if let DebugOverride::LogFile(path) = debug {
                self.logging.file = path.clone();
            }
        }
    }
}

fn resolved_config_path(override_path: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = override_path {
        return Some(path.to_path_buf());
    }

    config::resolved_paths(None)
        .into_iter()
        .find(|path| path.exists())
}

fn resolved_theme_path(override_path: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = override_path {
        return Some(path.to_path_buf());
    }

    theme::resolved_paths(None)
        .into_iter()
        .find(|path| path.exists())
}
