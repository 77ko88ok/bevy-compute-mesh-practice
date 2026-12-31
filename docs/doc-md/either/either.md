**either**

# Module: either

## Contents

**Macros**

- [`for_both`](#for_both) - Evaluate the provided expression for both [`Either::Left`] and [`Either::Right`].
- [`map_both`](#map_both) - Evaluate the provided expression for both [`Either::Left`] and [`Either::Right`],
- [`try_left`](#try_left) - Macro for unwrapping the left side of an [`Either`], which fails early
- [`try_right`](#try_right) - Dual to [`try_left!`], see its documentation for more information.

**Enums**

- [`Either`](#either) - The enum `Either` with variants `Left` and `Right` is a general purpose

---

## either::Either

*Enum*

The enum `Either` with variants `Left` and `Right` is a general purpose
sum type with two cases.

The `Either` type is symmetric and treats its variants the same way, without
preference.
(For representing success or error, use the regular `Result` enum instead.)

**Generic Parameters:**
- L
- R

**Variants:**
- `Left(L)` - A value of type `L`.
- `Right(R)` - A value of type `R`.

**Methods:**

- `fn into_inner(self: Self) -> T` - Extract the value of an either over two equivalent types.
- `fn map<F, M>(self: Self, f: F) -> Either<M, M>` - Map `f` over the contained value and return the result in the
- `fn factor_second(self: Self) -> (Either<L, R>, T)` - Factor out a homogeneous type from an either of pairs.
- `fn factor_first(self: Self) -> (T, Either<L, R>)` - Factor out a homogeneous type from an either of pairs.
- `fn factor_ok(self: Self) -> Result<T, Either<L, R>>` - Factors out a homogeneous type from an `Either` of [`Result`].
- `fn factor_err(self: Self) -> Result<Either<L, R>, E>` - Factors out a homogeneous type from an `Either` of [`Result`].
- `fn factor_none(self: Self) -> Option<Either<L, R>>` - Factors out `None` from an `Either` of [`Option`].
- `fn is_left(self: &Self) -> bool` - Return true if the value is the `Left` variant.
- `fn is_left_and<F>(self: Self, f: F) -> bool` - Returns `true` if the value is [`Left`] and the value inside of it matches a predicate.
- `fn is_right_and<F>(self: Self, f: F) -> bool` - Returns `true` if the value is [`Right`] and the value inside of it matches a predicate.
- `fn is_left_or<F>(self: Self, f: F) -> bool` - Returns `true` if the value is [`Left`], or value is [`Right`] and the value inside of it matches a predicate.
- `fn is_right_or<F>(self: Self, f: F) -> bool` - Returns `true` if the value is [`Right`], or value is [`Left`] and the value inside of it matches a predicate.
- `fn is_right(self: &Self) -> bool` - Return true if the value is the `Right` variant.
- `fn left(self: Self) -> Option<L>` - Convert the left side of `Either<L, R>` to an `Option<L>`.
- `fn right(self: Self) -> Option<R>` - Convert the right side of `Either<L, R>` to an `Option<R>`.
- `fn as_ref(self: &Self) -> Either<&L, &R>` - Convert `&Either<L, R>` to `Either<&L, &R>`.
- `fn as_mut(self: & mut Self) -> Either<& mut L, & mut R>` - Convert `&mut Either<L, R>` to `Either<&mut L, &mut R>`.
- `fn as_pin_ref(self: Pin<&Self>) -> Either<Pin<&L>, Pin<&R>>` - Convert `Pin<&Either<L, R>>` to `Either<Pin<&L>, Pin<&R>>`,
- `fn as_pin_mut(self: Pin<& mut Self>) -> Either<Pin<& mut L>, Pin<& mut R>>` - Convert `Pin<&mut Either<L, R>>` to `Either<Pin<&mut L>, Pin<&mut R>>`,
- `fn flip(self: Self) -> Either<R, L>` - Convert `Either<L, R>` to `Either<R, L>`.
- `fn map_left<F, M>(self: Self, f: F) -> Either<M, R>` - Apply the function `f` on the value in the `Left` variant if it is present rewrapping the
- `fn map_right<F, S>(self: Self, f: F) -> Either<L, S>` - Apply the function `f` on the value in the `Right` variant if it is present rewrapping the
- `fn map_left_or<F, S>(self: Self, default: S, f: F) -> S` - Returns the provided default (if [`Right`]), or
- `fn map_right_or<F, S>(self: Self, default: S, f: F) -> S` - Returns the provided default (if [`Left`]), or
- `fn map_either<F, G, M, S>(self: Self, f: F, g: G) -> Either<M, S>` - Apply the functions `f` and `g` to the `Left` and `Right` variants
- `fn map_either_with<Ctx, F, G, M, S>(self: Self, ctx: Ctx, f: F, g: G) -> Either<M, S>` - Similar to [`map_either`][Self::map_either], with an added context `ctx` accessible to
- `fn either<F, G, T>(self: Self, f: F, g: G) -> T` - Apply one of two functions depending on contents, unifying their result. If the value is
- `fn either_with<Ctx, F, G, T>(self: Self, ctx: Ctx, f: F, g: G) -> T` - Like [`either`][Self::either], but provide some context to whichever of the
- `fn left_and<S>(self: Self, other: Either<S, R>) -> Either<S, R>` - Returns `other` if the value is [`Left`], otherwise returns the [`Right`] value of `self`.
- `fn right_and<S>(self: Self, other: Either<L, S>) -> Either<L, S>` - Returns `other` if the value is [`Right`], otherwise returns the [`Left`] value of `self`.
- `fn left_and_then<F, S>(self: Self, f: F) -> Either<S, R>` - Apply the function `f` on the value in the `Left` variant if it is present.
- `fn right_and_then<F, S>(self: Self, f: F) -> Either<L, S>` - Apply the function `f` on the value in the `Right` variant if it is present.
- `fn into_iter(self: Self) -> Either<<L as >::IntoIter, <R as >::IntoIter>` - Convert the inner value to an iterator.
- `fn iter(self: &Self) -> Either<<&L as IntoIterator>::IntoIter, <&R as IntoIterator>::IntoIter>` - Borrow the inner value as an iterator.
- `fn iter_mut(self: & mut Self) -> Either<<& mut L as IntoIterator>::IntoIter, <& mut R as IntoIterator>::IntoIter>` - Mutably borrow the inner value as an iterator.
- `fn factor_into_iter(self: Self) -> IterEither<<L as >::IntoIter, <R as >::IntoIter>` - Converts an `Either` of `Iterator`s to be an `Iterator` of `Either`s
- `fn factor_iter(self: &Self) -> IterEither<<&L as IntoIterator>::IntoIter, <&R as IntoIterator>::IntoIter>` - Borrows an `Either` of `Iterator`s to be an `Iterator` of `Either`s
- `fn factor_iter_mut(self: & mut Self) -> IterEither<<& mut L as IntoIterator>::IntoIter, <& mut R as IntoIterator>::IntoIter>` - Mutably borrows an `Either` of `Iterator`s to be an `Iterator` of `Either`s
- `fn left_or(self: Self, other: L) -> L` - Return left value or given value
- `fn left_or_default(self: Self) -> L` - Return left or a default
- `fn left_or_else<F>(self: Self, f: F) -> L` - Returns left value or computes it from a closure
- `fn right_or(self: Self, other: R) -> R` - Return right value or given value
- `fn right_or_default(self: Self) -> R` - Return right or a default
- `fn right_or_else<F>(self: Self, f: F) -> R` - Returns right value or computes it from a closure
- `fn unwrap_left(self: Self) -> L` - Returns the left value
- `fn unwrap_right(self: Self) -> R` - Returns the right value
- `fn expect_left(self: Self, msg: &str) -> L` - Returns the left value
- `fn expect_right(self: Self, msg: &str) -> R` - Returns the right value
- `fn inspect_left<F>(self: Self, f: F) -> Self` - Calls a function with a reference to the contained value if [`Left`].
- `fn inspect_right<F>(self: Self, f: F) -> Self` - Calls a function with a reference to the contained value if [`Right`].
- `fn either_into<T>(self: Self) -> T` - Convert the contained value into `T`
- `fn cloned(self: Self) -> Either<L, R>` - Maps an `Either<&mut L, &mut R>` to an `Either<L, R>` by cloning the contents of
- `fn copied(self: Self) -> Either<L, R>` - Maps an `Either<&mut L, &mut R>` to an `Either<L, R>` by copying the contents of
- `fn cloned(self: Self) -> Either<L, R>` - Maps an `Either<&L, &R>` to an `Either<L, R>` by cloning the contents of
- `fn copied(self: Self) -> Either<L, R>` - Maps an `Either<&L, &R>` to an `Either<L, R>` by copying the contents of

**Traits:** Eq, Copy, FusedIterator

**Trait Implementations:**

- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut ::std::ffi::CStr`
- **LowerExp**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **AsRef**
  - `fn as_ref(self: &Self) -> &::std::ffi::CStr`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(r: Result<R, L>) -> Self`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut ::std::ffi::OsStr`
- **BufRead**
  - `fn fill_buf(self: & mut Self) -> io::Result<&[u8]>`
  - `fn consume(self: & mut Self, amt: usize)`
  - `fn read_until(self: & mut Self, byte: u8, buf: & mut std::vec::Vec<u8>) -> io::Result<usize>`
  - `fn read_line(self: & mut Self, buf: & mut std::string::String) -> io::Result<usize>`
- **Binary**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Write**
  - `fn write_str(self: & mut Self, s: &str) -> fmt::Result`
  - `fn write_char(self: & mut Self, c: char) -> fmt::Result`
  - `fn write_fmt(self: & mut Self, args: fmt::Arguments) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
  - `fn clone_from(self: & mut Self, source: &Self)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &::std::ffi::OsStr`
- **Error**
  - `fn source(self: &Self) -> Option<&dyn Error>`
  - `fn description(self: &Self) -> &str`
  - `fn cause(self: &Self) -> Option<&dyn Error>`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut ::std::path::Path`
- **ExactSizeIterator**
  - `fn len(self: &Self) -> usize`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Seek**
  - `fn seek(self: & mut Self, pos: SeekFrom) -> io::Result<u64>`
- **AsRef**
  - `fn as_ref(self: &Self) -> &::std::path::Path`
- **Extend**
  - `fn extend<T>(self: & mut Self, iter: T)`
- **DoubleEndedIterator**
  - `fn next_back(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn nth_back(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn rfold<Acc, G>(self: Self, init: Acc, f: G) -> Acc`
  - `fn rfind<P>(self: & mut Self, predicate: P) -> Option<<Self as >::Item>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **UpperExp**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Read**
  - `fn read(self: & mut Self, buf: & mut [u8]) -> io::Result<usize>`
  - `fn read_exact(self: & mut Self, buf: & mut [u8]) -> io::Result<()>`
  - `fn read_to_end(self: & mut Self, buf: & mut std::vec::Vec<u8>) -> io::Result<usize>`
  - `fn read_to_string(self: & mut Self, buf: & mut std::string::String) -> io::Result<usize>`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut str`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Pointer**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`
  - `fn fold<Acc, G>(self: Self, init: Acc, f: G) -> Acc`
  - `fn for_each<F>(self: Self, f: F)`
  - `fn count(self: Self) -> usize`
  - `fn last(self: Self) -> Option<<Self as >::Item>`
  - `fn nth(self: & mut Self, n: usize) -> Option<<Self as >::Item>`
  - `fn collect<B>(self: Self) -> B`
  - `fn partition<B, F>(self: Self, f: F) -> (B, B)`
  - `fn all<F>(self: & mut Self, f: F) -> bool`
  - `fn any<F>(self: & mut Self, f: F) -> bool`
  - `fn find<P>(self: & mut Self, predicate: P) -> Option<<Self as >::Item>`
  - `fn find_map<B, F>(self: & mut Self, f: F) -> Option<B>`
  - `fn position<P>(self: & mut Self, predicate: P) -> Option<usize>`
- **AsRef**
  - `fn as_ref(self: &Self) -> &str`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut [Target]`
- **Octal**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **AsRef**
  - `fn as_ref(self: &Self) -> &Target`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut Target`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Future**
  - `fn poll(self: Pin<& mut Self>, cx: & mut core::task::Context) -> core::task::Poll<<Self as >::Output>`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[Target]`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Write**
  - `fn write(self: & mut Self, buf: &[u8]) -> io::Result<usize>`
  - `fn write_all(self: & mut Self, buf: &[u8]) -> io::Result<()>`
  - `fn write_fmt(self: & mut Self, fmt: fmt::Arguments) -> io::Result<()>`
  - `fn flush(self: & mut Self) -> io::Result<()>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## either::for_both

*Declarative Macro*

Evaluate the provided expression for both [`Either::Left`] and [`Either::Right`].

This macro is useful in cases where both sides of [`Either`] can be interacted with
in the same way even though the don't share the same type.

Syntax:

- `either::for_both!(` *expression* `,` *pattern* `=>` *expression* `)`
- `either::for_both!(` *ident* `=>` *expression* `)`

Unlike [`map_both!`], this macro converges both variants to the type returned by the expression.

# Example

```
use either::Either;

fn length(owned_or_borrowed: Either<String, &'static str>) -> usize {
    either::for_both!(owned_or_borrowed, s => s.len())
}

fn main() {
    let borrowed = Either::Right("Hello world!");
    let owned = Either::Left("Hello world!".to_owned());

    assert_eq!(length(borrowed), 12);
    assert_eq!(length(owned), 12);
}
```

```
use either::Either;

fn length(s: Either<String, Vec<u8>>) -> usize {
    either::for_both!(s => s.len())
}

fn main() {
    let string = Either::Left("Hello world!".to_owned());
    let bytes = Either::Right(b"Hello world!".to_vec());

    assert_eq!(length(string), 12);
    assert_eq!(length(bytes), 12);
}
```

```rust
macro_rules! for_both {
    ($value:expr, $pattern:pat => $result:expr) => { ... };
    ($name:ident => $result:expr) => { ... };
}
```



## either::map_both

*Declarative Macro*

Evaluate the provided expression for both [`Either::Left`] and [`Either::Right`],
returning an [`Either`] with the results.

This macro is useful in cases where both sides of [`Either`] can be interacted with
in the same way even though the don't share the same type.

Syntax: `either::map_both!(` *expression* `,` *pattern* `=>` *expression* `)`

Unlike [`for_both!`], this macro returns an [`Either`] with the results of the expressions.

# Example

```
use either::Either;

struct Wrapper<T>(T);

fn wrap(
    owned_or_borrowed: Either<String, &'static str>,
) -> Either<Wrapper<String>, Wrapper<&'static str>> {
    either::map_both!(owned_or_borrowed, s => Wrapper(s))
}
```

```
use either::Either;

fn widen(x: Either<i32, u32>) -> Either<i64, u64> {
    either::map_both!(x => x.into())
}
```

```rust
macro_rules! map_both {
    ($value:expr, $pattern:pat => $result:expr) => { ... };
    ($name:ident => $result:expr) => { ... };
}
```



## either::try_left

*Declarative Macro*

Macro for unwrapping the left side of an [`Either`], which fails early
with the opposite side. Can only be used in functions that return
`Either` because of the early return of `Right` that it provides.

See also [`try_right!`] for its dual, which applies the same just to the
right side.

# Example

```
use either::{Either, Left, Right};

fn twice(wrapper: Either<u32, &str>) -> Either<u32, &str> {
    let value = either::try_left!(wrapper);
    Left(value * 2)
}

fn main() {
    assert_eq!(twice(Left(2)), Left(4));
    assert_eq!(twice(Right("ups")), Right("ups"));
}
```

```rust
macro_rules! try_left {
    ($expr:expr) => { ... };
}
```



## either::try_right

*Declarative Macro*

Dual to [`try_left!`], see its documentation for more information.

```rust
macro_rules! try_right {
    ($expr:expr) => { ... };
}
```



