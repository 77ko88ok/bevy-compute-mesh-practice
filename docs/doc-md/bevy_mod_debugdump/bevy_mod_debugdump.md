**bevy_mod_debugdump**

# Module: bevy_mod_debugdump

## Contents

**Modules**

- [`schedule_graph`](#schedule_graph)

**Functions**

- [`print_schedule_graph`](#print_schedule_graph) - Prints the schedule with default settings.
- [`schedule_graph_dot`](#schedule_graph_dot) - Formats the schedule into a dot graph.

---

## bevy_mod_debugdump::print_schedule_graph

*Function*

Prints the schedule with default settings.

```rust
fn print_schedule_graph<impl ScheduleLabel>(app: & mut bevy_app::App, schedule_label: impl Trait)
```



## Module: schedule_graph



## bevy_mod_debugdump::schedule_graph_dot

*Function*

Formats the schedule into a dot graph.

```rust
fn schedule_graph_dot<impl ScheduleLabel>(app: & mut bevy_app::App, label: impl Trait, settings: &schedule_graph::Settings) -> String
```



