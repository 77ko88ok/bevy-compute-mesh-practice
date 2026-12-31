**bevy_mod_debugdump > schedule_graph > settings**

# Module: schedule_graph::settings

## Contents

**Structs**

- [`NodeStyle`](#nodestyle)
- [`Settings`](#settings)
- [`Style`](#style)

**Enums**

- [`EdgeStyle`](#edgestyle)
- [`RankDir`](#rankdir)

**Functions**

- [`default_system_set_name`](#default_system_set_name)
- [`full_system_name`](#full_system_name)
- [`pretty_system_name`](#pretty_system_name)

---

## bevy_mod_debugdump::schedule_graph::settings::EdgeStyle

*Enum*

**Variants:**
- `None`
- `Line`
- `Polyline`
- `Curved`
- `Ortho`
- `Spline`

**Methods:**

- `fn as_dot(self: &Self) -> &'static str`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_mod_debugdump::schedule_graph::settings::NodeStyle

*Struct*

**Fields:**
- `bg_color: String`
- `text_color: String`
- `border_color: String`
- `border_width: String`



## bevy_mod_debugdump::schedule_graph::settings::RankDir

*Enum*

**Variants:**
- `TopDown`
- `LeftRight`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_mod_debugdump::schedule_graph::settings::Settings

*Struct*

**Fields:**
- `style: Style`
- `system_style: Box<dyn Fn>`
- `include_system: Option<Box<dyn Fn>>` - When set to `Some`, will only include systems matching the predicate, and their ancestor sets
- `collapse_single_system_sets: bool`
- `remove_transitive_edges: bool`
- `ambiguity_enable: bool`
- `ambiguity_enable_on_world: bool`
- `include_ambiguity: Option<Box<dyn Fn>>`
- `system_name: Box<dyn Fn>`
- `full_system_name: Box<dyn Fn>`
- `system_set_name: Box<dyn Fn>`

**Methods:**

- `fn filter_name<impl Fn(&str) -> bool + 'static>(self: Self, filter: impl Trait) -> Self` - Set the `include_system` predicate to match only systems for which their names matches `filter`
- `fn filter_in_crate(self: Self, crate_: &str) -> Self` - Set the `include_system` predicate to only match systems from the specified crate
- `fn filter_in_crates(self: Self, crates: &[&str]) -> Self` - Set the `include_system` predicate to only match systems from the specified crates
- `fn get_system_style(self: &Self, system: &ScheduleSystem) -> NodeStyle`
- `fn without_single_ambiguities_on<T>(self: Self) -> Self` - Specifies `include_ambiguity` to ignore ambiguities that are only ambiguous with regard to `T`
- `fn without_single_ambiguities_on_one_of(self: Self, type_ids: &[TypeId]) -> Self` - Specifies `include_ambiguity` to ignore ambiguities that are exactly one of the given `type_ids`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_mod_debugdump::schedule_graph::settings::Style

*Struct*

**Fields:**
- `schedule_rankdir: RankDir`
- `edge_style: EdgeStyle`
- `fontname: String`
- `color_background: String`
- `color_set: String`
- `color_set_label: String`
- `color_set_border: String`
- `color_edge: Vec<String>`
- `multiple_set_edge_color: String`
- `ambiguity_color: String`
- `ambiguity_bgcolor: String`
- `penwidth_edge: f32`

**Methods:**

- `fn light() -> Style`
- `fn dark_discord() -> Style`
- `fn dark_github() -> Style`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_mod_debugdump::schedule_graph::settings::default_system_set_name

*Function*

```rust
fn default_system_set_name(system_set: &dyn SystemSet) -> String
```



## bevy_mod_debugdump::schedule_graph::settings::full_system_name

*Function*

```rust
fn full_system_name(system: &bevy_ecs::system::ScheduleSystem) -> String
```



## bevy_mod_debugdump::schedule_graph::settings::pretty_system_name

*Function*

```rust
fn pretty_system_name(system: &bevy_ecs::system::ScheduleSystem) -> String
```



