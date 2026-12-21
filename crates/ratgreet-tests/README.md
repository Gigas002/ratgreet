# ratgreet-tests

End-to-end tests: the greeter run against greetd-stub on a test terminal, driven by keys,
asserted on what it draws and how it exits: the real loop, with a test terminal, a console
that changes nothing and a redraw every half second in place of the key reader. It holds
no production code.

May depend on: nothing at run time; its tests use `ratgreet-core`, `ratgreet` and `ratatui`
([docs/CRATES.md](../../docs/CRATES.md)).
