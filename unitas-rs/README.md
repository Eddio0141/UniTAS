# unitas-rs

Native library of UniTAS. Currently works together with the C# mod of UniTAS.

# project structure

```
|
|---- pattern/ - Library for memory pattern matching
|
|---- pattern-macro/ - Proc macro for creating a memory pattern with ease
|
|---- src/ - Main library for unitas-rs
|    |
|    |---- lib.rs - Initialisation and setup of unitas-rs
|    |
|    |---- logger.rs - Logger implementation
|    |
|    |---- exports.rs - All exported symbols
|    |
|    |---- memory.rs - Memory related operations, such as searching for addresses, or common symbols
|    |
|    |---- hooks.rs - Hook installation and other hook related utilities
|    |
|    |---- hooks/ - All hooks, separated into modules by category. All states unrelated to patches such as, Unity / OS / unitas-rs callback, should be stored in `state/` module.
|    |
|    |---- info/ - Information about the game, unity engine, and anything else useful
|    |
|    |---- state/ - State of Unity, Operating system, and 
```
