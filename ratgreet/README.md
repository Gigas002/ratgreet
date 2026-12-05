# ratgreet

The ratgreet binary: the command line, the config and theme files and the settings resolved
from them, logging, the terminal (setting it up, reading keys, drawing), and the loop. The
login itself is `libratgreet`'s.

May depend on: `libratgreet`, `ratgreet-tui-ui`; restricted libraries: `clap`, `ratatui`,
`toml`, `tracing-subscriber` ([docs/CRATES.md](../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `cli`, `config`, `theme`, `settings` | The flags, the files, and the settings resolved from them; `theme` builds the `Palette` |
| `logger` | Logging to a file |
| `ui` | Drawing the greeter with `ratgreet-tui-ui`; `ui::input`: reading the terminal's keys |
| `app` | Terminal setup and restore, connecting to greetd, the loop |
