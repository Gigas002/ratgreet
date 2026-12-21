# ratgreet

The ratgreet binary: the command line, the config and theme files and the settings resolved
from them, logging, the terminal (setting it up, reading keys), the greeter screen, and
the loop. The
login itself is `ratgreet-core`'s.

May depend on: `ratgreet-core`, `ratgreet-tui-ui`; restricted libraries: `clap`, `ratatui`,
`toml`, `tracing-subscriber` ([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli`, `config`, `theme`, `settings` | The flags, the files, and the settings resolved from them; `theme` builds the `Palette` |
| `logger` | Logging to a file |
| `ui` | The loop over its ports (an inbox of events, the terminal, a `Clock`, a `Console`); `ui::input`: reading the terminal's keys |
| `screens::greeter` | The screen's `Options` (the look from the theme and config), `view_model` (what shows, as plain data), `view` (drawing it) |
| `widgets` | The status bar, the login panel, a menu, the command editor, the processing panel; the layout they share |
| `strings` | The UI's English strings |
| `app` | Terminal setup and restore, the real `Console`, the greeter built from the settings and connected to greetd |
