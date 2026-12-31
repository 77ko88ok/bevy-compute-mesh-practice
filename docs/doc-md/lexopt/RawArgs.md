**lexopt > RawArgs**

# Module: RawArgs

## Contents

**Functions**

- [`as_slice`](#as_slice) - Return the remaining arguments as a slice.
- [`peek`](#peek) - Return a reference to the next() value without consuming it.

---

## lexopt::RawArgs::as_slice

*Function*

Return the remaining arguments as a slice.

```rust
fn as_slice(self: &Self) -> &[OsString]
```



## lexopt::RawArgs::peek

*Function*

Return a reference to the next() value without consuming it.

An argument you peek but do not consume will still be seen by `Parser`
if you resume parsing.

See [`Iterator::peekable`], [`std::iter::Peekable::peek`].

```rust
fn peek(self: &Self) -> Option<&OsStr>
```



