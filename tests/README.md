# ratgreet-tests

End-to-end tests: the greeter run against greetd-stub on a test terminal, driven by keys,
asserted on what it draws and how it exits. It holds no production code.

May depend on: nothing at run time; its tests use `libratgreet`, `ratgreet` and `ratatui`
([docs/CRATES.md](../docs/CRATES.md)).
