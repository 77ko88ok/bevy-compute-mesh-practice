**bevy_mod_debugdump > cli**

# Module: cli

## Contents

**Structs**

- [`CommandLineArgs`](#commandlineargs) - Check the command line for arguments relevant to this crate.

---

## bevy_mod_debugdump::cli::CommandLineArgs

*Struct*

Check the command line for arguments relevant to this crate.

## Dump the schedule graph

Use `dump-update-schedule <file.dot>` to dump the `Update` schedule graph.

## Exit the app

By default the app will exit after performing the dump. If you want to keep
the app running, use `--no-exit`.

# Usage

Set up your app as usual. No log disabling required. Add the
`bevy_mod_debugdump::CommandLineArgs` plugin at the end. And run your app.

```rust,no_run
use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        // Include all other setup as normal.
        .add_plugins(bevy_mod_debugdump::CommandLineArgs)
        .run();
}
```


**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, _app: & mut App)`
  - `fn finish(self: &Self, app: & mut App)`



