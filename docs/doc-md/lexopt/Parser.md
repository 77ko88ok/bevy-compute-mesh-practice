**lexopt > Parser**

# Module: Parser

## Contents

**Functions**

- [`bin_name`](#bin_name) - The name of the command, as in the zeroth argument of the process.
- [`from_env`](#from_env) - Create a parser from the environment using [`std::env::args_os`].
- [`from_iter`](#from_iter) - Create a parser from an iterator. This is useful for testing among other things.
- [`next`](#next) - Get the next option or positional argument.
- [`optional_value`](#optional_value) - Get a value only if it's concatenated to an option, as in `-ovalue` or
- [`raw_args`](#raw_args) - Take raw arguments from the original command line.
- [`set_short_equals`](#set_short_equals) - Configure whether to parse an equals sign (`=`) for short options.
- [`try_raw_args`](#try_raw_args) - Take raw arguments from the original command line, *if* the current argument
- [`value`](#value) - Get a value for an option.
- [`values`](#values) - Gather multiple values for an option.

---

## lexopt::Parser::bin_name

*Function*

The name of the command, as in the zeroth argument of the process.

This is intended for use in messages. If the name is not valid unicode
it will be sanitized with replacement characters as by
[`String::from_utf8_lossy`].

To get the current executable, use [`std::env::current_exe`].

# Example
```
let mut parser = lexopt::Parser::from_env();
let bin_name = parser.bin_name().unwrap_or("myapp");
println!("{}: Some message", bin_name);
```

```rust
fn bin_name(self: &Self) -> Option<&str>
```



## lexopt::Parser::from_env

*Function*

Create a parser from the environment using [`std::env::args_os`].

This is the usual way to create a `Parser`.

```rust
fn from_env() -> Parser
```



## lexopt::Parser::from_iter

*Function*

Create a parser from an iterator. This is useful for testing among other things.

The first item from the iterator **must** be the binary name, as from [`std::env::args_os`].

The iterator is consumed immediately.

# Example
```
let mut parser = lexopt::Parser::from_iter(&["myapp", "-n", "10", "./foo.bar"]);
```

```rust
fn from_iter<I>(args: I) -> Parser
```



## lexopt::Parser::next

*Function*

Get the next option or positional argument.

A return value of `Ok(None)` means the command line has been exhausted.

Options that are not valid unicode are transformed with replacement
characters as by [`String::from_utf8_lossy`].

# Errors

[`Error::UnexpectedValue`] is returned if the last option had a
value that hasn't been consumed, as in `--option=value` or `-o=value`.

It's possible to continue parsing after an error (but this is rarely useful).

```rust
fn next(self: & mut Self) -> Result<Option<Arg>, Error>
```



## lexopt::Parser::optional_value

*Function*

Get a value only if it's concatenated to an option, as in `-ovalue` or
`--option=value` or `-o=value`, but not `-o value` or `--option value`.

```rust
fn optional_value(self: & mut Self) -> Option<OsString>
```



## lexopt::Parser::raw_args

*Function*

Take raw arguments from the original command line.

This returns an iterator of [`OsString`]s. Any arguments that are not
consumed are kept, so you can continue parsing after you're done with
the iterator.

To inspect an argument without consuming it, use [`RawArgs::peek`] or
[`RawArgs::as_slice`].

# Errors

Returns an [`Error::UnexpectedValue`] if the last option had a left-over
argument, as in `--option=value`, `-ovalue`, or if it was midway through
an option chain, as in `-abc`. The iterator only yields whole arguments.
To avoid this, use [`try_raw_args()`][Parser::try_raw_args].

After this error the method is guaranteed to succeed, as it consumes the
rest of the argument.

# Example
As soon as a free-standing argument is found, consume the other arguments
as-is, and build them into a command.
```
# fn main() -> Result<(), lexopt::Error> {
# use lexopt::prelude::*;
# use std::ffi::OsString;
# use std::path::PathBuf;
# let mut parser = lexopt::Parser::from_args(&["-x", "echo", "-n", "'Hello, world'"]);
# while let Some(arg) = parser.next()? {
# match arg {
Value(prog) => {
    let args: Vec<_> = parser.raw_args()?.collect();
    let command = std::process::Command::new(prog).args(args);
}
# _ => (), }} Ok(()) }
```

```rust
fn raw_args(self: & mut Self) -> Result<RawArgs, Error>
```



## lexopt::Parser::set_short_equals

*Function*

Configure whether to parse an equals sign (`=`) for short options.

If this is **true** (the default), `-o=foobar` will be interpreted as
the option `-o` with the value `foobar`.

If this is **false**, `-o=foobar` will be interpreted as
the option `-o` with the value `=foobar`.

Note that even if this is `true` the equals sign is optional. That is,
`-ofoobar` and `-o foobar` are always interpreted as `-o` with the value
`foobar` regardless of this setting.

Most other argument parsers treat the equals sign as part of the value,
but the syntax is notably accepted by [`clap`](https://docs.rs/clap/latest/clap/)
and by Python's [`argparse`](https://docs.python.org/3/library/argparse.html).

You may want to disable this setting if it's common for an option's value
to start with an equals sign. The Unix `cut` command for example is sometimes
used with `-d=`, where `"="` is the value belonging to the `-d` option. By default
the empty string `""` is parsed instead.

# Example

You can configure this right after creating the parser:
```
let mut parser = lexopt::Parser::from_env();
parser.set_short_equals(false);
```

You could also do it temporarily, for an individual option:
```
# fn main() -> Result<(), lexopt::Error> {
# use lexopt::prelude::*;
# let mut parser = lexopt::Parser::from_args(&["-d=", "key=value"]);
# let mut delimiter = None;
# while let Some(arg) = parser.next()? {
# match arg {
Short('d') | Long("delimiter") => {
    parser.set_short_equals(false);
    delimiter = Some(parser.value()?.string()?);
    parser.set_short_equals(true);
}
# _ => (), }} Ok(()) }
```

```rust
fn set_short_equals(self: & mut Self, on: bool)
```



## lexopt::Parser::try_raw_args

*Function*

Take raw arguments from the original command line, *if* the current argument
has finished processing.

Unlike [`raw_args()`][Parser::raw_args] this does not consume any value
in case of a left-over argument. This makes it safe to call at any time.

It returns `None` exactly when [`optional_value()`][Parser::optional_value]
would return `Some`.

Note: If no arguments are left then it returns an empty iterator (not `None`).

# Example
Process arguments of the form `-123` as numbers. For a complete runnable version of
this example, see
[`examples/nonstandard.rs`](https://github.com/blyxxyz/lexopt/blob/e3754e6f24506afb42394602fc257b1ad9258d84/examples/nonstandard.rs).
```
# fn main() -> Result<(), lexopt::Error> {
# use lexopt::prelude::*;
# use std::ffi::OsString;
# use std::path::PathBuf;
# let mut parser = lexopt::Parser::from_iter(&["-13"]);
fn parse_dashnum(parser: &mut lexopt::Parser) -> Option<u64> {
    let mut raw = parser.try_raw_args()?;
    let arg = raw.peek()?.to_str()?;
    let num = arg.strip_prefix('-')?.parse::<u64>().ok()?;
    raw.next(); // Consume the argument we just parsed
    Some(num)
}

loop {
    if let Some(num) = parse_dashnum(&mut parser) {
        println!("Got number {}", num);
    } else if let Some(arg) = parser.next()? {
        match arg {
            // ...
            # _ => (),
        }
    } else {
        break;
    }
}
# Ok(()) }
```

```rust
fn try_raw_args(self: & mut Self) -> Option<RawArgs>
```



## lexopt::Parser::value

*Function*

Get a value for an option.

This function should normally be called right after seeing an option
that expects a value, with positional arguments being collected
using [`next()`][Parser::next].

A value is collected even if it looks like an option
(i.e., starts with `-`).

# Errors

An [`Error::MissingValue`] is returned if the end of the command
line is reached.

```rust
fn value(self: & mut Self) -> Result<OsString, Error>
```



## lexopt::Parser::values

*Function*

Gather multiple values for an option.

This is used for options that take multiple arguments, such as a
`--command` flag that's invoked as `app --command echo 'Hello world'`.

It will gather arguments until another option is found, or `--` is found, or
the end of the command line is reached. This differs from `.value()`, which
takes a value even if it looks like an option.

On success the resulting iterator will yield at least one value.

An equals sign (`=`) will limit this to a single value. That means `-a=b c` and
`--opt=b c` will only yield `"b"` while `-a b c`, `-ab c` and `--opt b c` will
yield `"b"`, `"c"`.

(If [`short_equals`](Self::set_short_equals) is disabled then `-a=b c` will yield
`"=b"`, `"c"`.)

# Errors
If not at least one value is found then [`Error::MissingValue`] is returned.

# Example
```
# fn main() -> Result<(), lexopt::Error> {
# use lexopt::prelude::*;
# use std::ffi::OsString;
# use std::path::PathBuf;
# let mut parser = lexopt::Parser::from_args(&["a", "b", "-x", "one", "two", "three", "four"]);
let arguments: Vec<OsString> = parser.values()?.collect();
# assert_eq!(arguments, &["a", "b"]);
# let _ = parser.next();
let at_most_three_files: Vec<PathBuf> = parser.values()?.take(3).map(Into::into).collect();
# assert_eq!(parser.raw_args()?.as_slice(), &["four"]);
for value in parser.values()? {
    // ...
}
# Ok(()) }
```

```rust
fn values(self: & mut Self) -> Result<ValuesIter, Error>
```



