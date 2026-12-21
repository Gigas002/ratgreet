# ratgreet-core

The greeter without a screen: the conversation with greetd, the login under way (the
user name, greetd's prompts and the answers typed), what each key does, the sessions found
on disk, the power menu, and the machine's details (host name, `/etc/issue`, caps lock). A
frontend turns its input into `Key`s and draws the `Greeter`.

May depend on: no workspace crate; restricted libraries: `greetd_ipc`
([docs/CRATES.md](../../docs/CRATES.md)).

| Module | What |
| ------ | ---- |
| `greeter` | `Greeter`, the login's state: mode, buffers, menus, the connection (no layout) |
| `keyboard` | `handle`: what a key does in each mode |
| `key` | `Key`, `KeyCode`, `Modifiers`: a key press, terminal-free |
| `ipc` | `Ipc`: the queue of requests to greetd and its answers |
| `event` | `Event`: what the loop handles |
| `clock` | The `Clock` port (`SystemClock`, `ManualClock`) |
| `info` | Host name, `/etc/issue`, sessions on disk, caps lock |
| `model` | Menus, sessions, power entries, masked strings |
| `power` | Shutdown and reboot commands |
