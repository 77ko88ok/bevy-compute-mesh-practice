**bevy_mod_debugdump > schedule_graph > system_style**

# Module: schedule_graph::system_style

## Contents

**Structs**

- [`SystemStyle`](#systemstyle)

**Functions**

- [`color_to_hex`](#color_to_hex)
- [`system_to_style`](#system_to_style)

---

## bevy_mod_debugdump::schedule_graph::system_style::SystemStyle

*Struct*

**Fields:**
- `bg_color: bevy_color::Color`
- `text_color: Option<bevy_color::Color>`
- `border_color: Option<bevy_color::Color>`
- `border_width: f32`



## bevy_mod_debugdump::schedule_graph::system_style::color_to_hex

*Function*

```rust
fn color_to_hex(color: bevy_color::Color) -> String
```



## bevy_mod_debugdump::schedule_graph::system_style::system_to_style

*Function*

```rust
fn system_to_style(system: &bevy_ecs::system::ScheduleSystem) -> SystemStyle
```



