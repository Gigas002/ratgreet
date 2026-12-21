# ratgreet-tui-ui

ratgreet's terminal design system, on ratatui: the colors and the pieces the greeter is
drawn with, from plain values. It knows nothing of greetd, logins or the theme file.

May depend on: no workspace crate; restricted libraries: `ratatui`
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `tokens::color` | `parse`: a color name or `#RGB[A]` / `#RRGGBB[AA]` |
| `tokens::palette` | `Role`, `Palette`: a color per role, its fallbacks, each role's style |
| `atoms` | `key_hint`, `action`, `prompt`, `text`, `menu_entry` |
| `molecules::panel` | `panel`: a bordered, optionally titled block |
