# Plan: ratgreet

## Goal

Bring ratgreet onto the layered architecture of [ARCHITECTURE.md](ARCHITECTURE.md) (§0,
"Migration pending") without changing anything a user sees: the same keys, the same
screens cell for cell and style for style, the same talk with greetd, config, theme, flags
and exit codes. Done when §0 lists no pending item and `scripts/gates.sh`, with the
`crates` gate, passes.

## Decisions

Asked (the user, 2026-12-05, QA selector): the full migration, not boundaries only;
dependencies to their latest versions, majors included; dependabot groups all updates
into one pull request.

Chosen (details in [DECISIONS.md](DECISIONS.md)):

- libratgreet takes keys as its own `Key` (a code and modifiers), not crossterm's: reading
  the terminal moves to the binary, and libratgreet no longer depends on ratatui.
- The loop's ports are an inbox of events (keys, a redraw, greetd's answers, power
  commands, exit) and a `Clock` for the time line; the terminal is ratatui's backend,
  given to the loop. With them, the tests drive the real loop with fakes, and the
  `test-harness` feature, which switched production code off for the tests, goes.
- What only the look uses (the width, paddings, alignment, the time line, how secrets
  show) leaves libratgreet's `Greeter` for the screen's options; the login state (mode,
  buffers, cursor, sessions, power menu) stays in libratgreet, where keys change it.

## Interface

Unchanged: [README.md](../README.md), except that the packaging note about `test-harness`
goes with the feature.

## Architecture

| Crate | Module | Responsibility |
| ----- | ------ | -------------- |
| libratgreet | `greeter/`, `ipc/`, `keyboard/`, `model/`, `power/`, `info/` | As today; keys as `keyboard::Key`; no layout |
| libratgreet | `event/` | The events the loop handles (no terminal reading) |
| libratgreet | `clock/` | The `Clock` port (`SystemClock`, `ManualClock`): the local date and time |
| ratgreet-tui-ui | `tokens/` | Theme colors (`#RRGGBB`, names) and the `Palette` of roles (from `color/`, `ui/common/style.rs`) |
| ratgreet-tui-ui | `atoms/` | A key hint, an action, a prompt label, plain text, a menu option |
| ratgreet-tui-ui | `molecules/` | A titled panel |
| ratgreet | `ui/` | The loop over its ports; the terminal's key reader |
| ratgreet | `screens/greeter/` | Options; `view_model/` (time line, status bar, the panel for the mode, cursor); `view/` |
| ratgreet | `widgets/` | The status bar, the login panel, a menu, the command panel, the processing panel |
| ratgreet | `app/` | Terminal setup and restore, connecting to greetd, the threads, the screen run in the loop |
| ratgreet | `cli/`, `config/`, `theme/`, `settings/`, `logger/` | As today; `theme/` builds a `Palette` |

**Crate rules**: [CRATES.md](../crates/README.md) as agreed; no change.

**Screens**: one, the greeter, in the modes it has today (username, password, command,
sessions, power, processing).

## Risks and unknowns

| Risk | Check | Decides |
| ---- | ----- | ------- |
| The split changes what is drawn or said to greetd | 297 scripted sessions against the greetd stub (3 configs, 3 themes, 11 key scripts: logins, a wrong password, MFA, the command editor, the session and power menus; 3 terminal sizes): every frame's cells and styles, the cursor, the mode, the exit status and the events sent, before and after | Nothing ships until they're identical |
| The real terminal behaves differently from the test backend | The release binary in a pseudo-terminal against greetd-stub: log in, a wrong password, each menu | Same |

## Milestones and steps

### 1. The layered architecture

- [x] 1.1 Dependencies updated, dependabot grouped (9a30188).
- [x] 1.2 Workspace lints; public items documented; libratgreet's `Key` and `Clock`; the
      key reader moves to the binary; libratgreet without ratatui.
- [x] 1.3 `ratgreet-tui-ui`: tokens, atoms, molecules; `theme/` builds a `Palette`.
- [x] 1.4 Layout leaves `Greeter`; the loop with its ports, `screens/greeter` as options +
      view model + view, `widgets/`; `ui/`'s drawing code removed; `test-harness` removed.
      Done when the 297 sessions are identical.
- [x] 1.5 The template's scripts and the `crates` gate in CI; AGENTS.md's commands; §0's
      Migration pending emptied.

## Progress

- 1.1 9a30188.
- 1.2: the 297 sessions are identical. The time line and `/etc/issue` read
  `SystemClock` directly until step 1.4. The binary's unused `greetd_ipc` dependency
  is gone.
- 1.3: the old drawing code draws with the `Palette`, the atoms and the panel; the 297
  sessions are identical. `color/` moved into the design system with its tests.
- 1.4: the screen draws from a view model; the loop takes an inbox, the terminal, a
  `Clock` and a `Console` (caps lock, the terminal's modes). The 297 sessions are
  identical; the 14 end-to-end tests run the real loop. They hung at first: the loop now
  clears the terminal in tests too, and the test backend's `clear_region(All)` took its
  buffer's lock twice; fixed in the test backend.
- The end-to-end tests flaked under `stress.sh 20` after 1.4 (4 failures in 80 runs, 0 in
  80 at 1.3): they asserted on the next frame, and the old draw, which took the greeter's
  write lock, had happened to wait for greetd's answer. They now wait a few frames for
  what they assert and fail when their script doesn't finish (it passed silently after 5
  seconds); 0 failures in 80 runs.
- 1.5: the template's scripts, the `crates` job in CI, release builds stripped; §0 has
  nothing pending. `scripts/gates.sh` passes ("4 crates follow"); `stress.sh 20`, 0
  failures. The release binary in a pseudo-terminal against greetd-stub (a login; a wrong
  password, the command editor, the sessions and power menus) draws what the 1.3 binary
  draws, the clock aside.
