**slab > Slab**

# Module: Slab

## Contents

**Functions**

- [`get`](#get) - Return a reference to the value associated with the given key.
- [`get2_mut`](#get2_mut) - Return two mutable references to the values associated with the two
- [`get_disjoint_mut`](#get_disjoint_mut) - Returns mutable references to many indices at once.
- [`get_mut`](#get_mut) - Return a mutable reference to the value associated with the given key.
- [`remove`](#remove) - Remove and return the value associated with the given key.
- [`try_remove`](#try_remove) - Tries to remove the value associated with the given key,

---

## slab::Slab::get

*Function*

Return a reference to the value associated with the given key.

If the given key is not associated with a value, then `None` is
returned.

# Examples

```
# use slab::*;
let mut slab = Slab::new();
let key = slab.insert("hello");

assert_eq!(slab.get(key), Some(&"hello"));
assert_eq!(slab.get(123), None);
```

```rust
fn get(self: &Self, key: usize) -> Option<&T>
```



## slab::Slab::get2_mut

*Function*

Return two mutable references to the values associated with the two
given keys simultaneously.

If any one of the given keys is not associated with a value, then `None`
is returned.

This function can be used to get two mutable references out of one slab,
so that you can manipulate both of them at the same time, eg. swap them.

# Panics

This function will panic if `key1` and `key2` are the same.

# Examples

```
# use slab::*;
use std::mem;

let mut slab = Slab::new();
let key1 = slab.insert(1);
let key2 = slab.insert(2);
let (value1, value2) = slab.get2_mut(key1, key2).unwrap();
mem::swap(value1, value2);
assert_eq!(slab[key1], 2);
assert_eq!(slab[key2], 1);
```

```rust
fn get2_mut(self: & mut Self, key1: usize, key2: usize) -> Option<(& mut T, & mut T)>
```



## slab::Slab::get_disjoint_mut

*Function*

Returns mutable references to many indices at once.

Returns [`GetDisjointMutError`] if the indices are out of bounds,
overlapping, or vacant.

```rust
fn get_disjoint_mut<const N>(self: & mut Self, keys: [usize; N]) -> Result<[& mut T; N], GetDisjointMutError>
```



## slab::Slab::get_mut

*Function*

Return a mutable reference to the value associated with the given key.

If the given key is not associated with a value, then `None` is
returned.

# Examples

```
# use slab::*;
let mut slab = Slab::new();
let key = slab.insert("hello");

*slab.get_mut(key).unwrap() = "world";

assert_eq!(slab[key], "world");
assert_eq!(slab.get_mut(123), None);
```

```rust
fn get_mut(self: & mut Self, key: usize) -> Option<& mut T>
```



## slab::Slab::remove

*Function*

Remove and return the value associated with the given key.

The key is then released and may be associated with future stored
values.

# Panics

Panics if `key` is not associated with a value.

# Examples

```
# use slab::*;
let mut slab = Slab::new();

let hello = slab.insert("hello");

assert_eq!(slab.remove(hello), "hello");
assert!(!slab.contains(hello));
```

```rust
fn remove(self: & mut Self, key: usize) -> T
```



## slab::Slab::try_remove

*Function*

Tries to remove the value associated with the given key,
returning the value if the key existed.

The key is then released and may be associated with future stored
values.

# Examples

```
# use slab::*;
let mut slab = Slab::new();

let hello = slab.insert("hello");

assert_eq!(slab.try_remove(hello), Some("hello"));
assert!(!slab.contains(hello));
```

```rust
fn try_remove(self: & mut Self, key: usize) -> Option<T>
```



