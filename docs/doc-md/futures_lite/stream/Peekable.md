**futures_lite > stream > Peekable**

# Module: stream::Peekable

## Contents

**Functions**

- [`peek`](#peek) - Returns a reference to the [`next`](StreamExt::next) value without advancing the stream.
- [`peek_mut`](#peek_mut) - Returns a mutable reference to the [`next`](StreamExt::next) value without advancing the stream.

---

## futures_lite::stream::Peekable::peek

*Function*

Returns a reference to the [`next`](StreamExt::next) value without advancing the stream.

# Examples

```
use futures_lite::stream::{self, StreamExt};

# spin_on::spin_on(async {
let mut stream = stream::iter(0..3).peekable();

// multiple `peek` calls don't advance the stream further
assert_eq!(stream.peek().await, Some(&0));
assert_eq!(stream.peek().await, Some(&0));

// the `next` call advances the stream and consumes the value
assert_eq!(stream.next().await, Some(0));

assert_eq!(stream.peek().await, Some(&1));
assert_eq!(stream.next().await, Some(1));
assert_eq!(stream.next().await, Some(2));

assert_eq!(stream.peek().await, None);
assert_eq!(stream.next().await, None);
# });
```

```rust
fn peek(self: & mut Self) -> Peek<S>
```



## futures_lite::stream::Peekable::peek_mut

*Function*

Returns a mutable reference to the [`next`](StreamExt::next) value without advancing the stream.

# Examples

```
use futures_lite::stream::{self, StreamExt};

# spin_on::spin_on(async {
let mut stream = stream::iter(0..2).peekable();
assert_eq!(stream.peek_mut().await, Some(&mut 0));
assert_eq!(stream.next().await, Some(0));

// use `peek_mut` to mutate next item
if let Some(p) = stream.peek_mut().await {
    *p = 10;
}

assert_eq!(stream.next().await, Some(10));

assert_eq!(stream.peek().await, None);
assert_eq!(stream.next().await, None);
# });
```

```rust
fn peek_mut(self: & mut Self) -> PeekMut<S>
```



