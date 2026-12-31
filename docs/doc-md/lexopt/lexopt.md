**lexopt**

# Module: lexopt

## Contents

**Modules**

- [`prelude`](#prelude) - A small prelude for processing arguments.

**Structs**

- [`Parser`](#parser) - A parser for command line arguments.
- [`RawArgs`](#rawargs) - An iterator for the remaining raw arguments, returned by [`Parser::raw_args`].
- [`ValuesIter`](#valuesiter) - An iterator for multiple option-arguments, returned by [`Parser::values`].

**Enums**

- [`Arg`](#arg) - A command line argument found by [`Parser`], either an option or a positional argument.
- [`Error`](#error) - An error during argument parsing.

**Traits**

- [`ValueExt`](#valueext) - An optional extension trait with methods for parsing [`OsString`]s.

---

## lexopt::Arg

*Enum*

A command line argument found by [`Parser`], either an option or a positional argument.

**Generic Parameters:**
- 'a

**Variants:**
- `Short(char)` - A short option, e.g. `Short('q')` for `-q`.
- `Long(&'a str)` - A long option, e.g. `Long("verbose")` for `--verbose`. (The dashes are not included.)
- `Value(std::OsString)` - A positional argument, e.g. `/dev/null`.

**Methods:**

- `fn unexpected(self: Self) -> Error` - Convert an unexpected argument into an error.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## lexopt::Error

*Enum*

An error during argument parsing.

This implements `From<String>` and `From<&str>`, for easy ad-hoc error
messages.

**Variants:**
- `MissingValue{ option: Option<String> }` - An option argument was expected but was not found.
- `UnexpectedOption(String)` - An unexpected option was found.
- `UnexpectedArgument(std::OsString)` - A positional argument was found when none was expected.
- `UnexpectedValue{ option: String, value: std::OsString }` - An option had a value when none was expected.
- `ParsingFailed{ value: String, error: Box<dyn std::error::Error> }` - Parsing a value failed. Returned by methods on [`ValueExt`].
- `NonUnicodeValue(std::OsString)` - A value was found that was not valid unicode.
- `Custom(Box<dyn std::error::Error>)` - For custom error messages in application code.

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> Option<&dyn std::error::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut std::fmt::Formatter) -> std::fmt::Result`
- **From**
  - `fn from(arg: OsString) -> Self`
- **From**
  - `fn from(msg: &'a str) -> Self`
- **From**
  - `fn from(msg: String) -> Self`



## lexopt::Parser

*Struct*

A parser for command line arguments.

**Methods:**

- `fn next(self: & mut Self) -> Result<Option<Arg>, Error>` - Get the next option or positional argument.
- `fn value(self: & mut Self) -> Result<OsString, Error>` - Get a value for an option.
- `fn values(self: & mut Self) -> Result<ValuesIter, Error>` - Gather multiple values for an option.
- `fn raw_args(self: & mut Self) -> Result<RawArgs, Error>` - Take raw arguments from the original command line.
- `fn try_raw_args(self: & mut Self) -> Option<RawArgs>` - Take raw arguments from the original command line, *if* the current argument
- `fn bin_name(self: &Self) -> Option<&str>` - The name of the command, as in the zeroth argument of the process.
- `fn optional_value(self: & mut Self) -> Option<OsString>` - Get a value only if it's concatenated to an option, as in `-ovalue` or
- `fn from_env() -> Parser` - Create a parser from the environment using [`std::env::args_os`].
- `fn from_iter<I>(args: I) -> Parser` - Create a parser from an iterator. This is useful for testing among other things.
- `fn from_args<I>(args: I) -> Parser` - Create a parser from an iterator that does **not** include the binary name.
- `fn set_short_equals(self: & mut Self, on: bool)` - Configure whether to parse an equals sign (`=`) for short options.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## lexopt::RawArgs

*Struct*

An iterator for the remaining raw arguments, returned by [`Parser::raw_args`].

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Methods:**

- `fn peek(self: &Self) -> Option<&OsStr>` - Return a reference to the next() value without consuming it.
- `fn next_if<impl FnOnce(&OsStr) -> bool>(self: & mut Self, func: impl Trait) -> Option<OsString>` - Consume and return the next argument if a condition is true.
- `fn as_slice(self: &Self) -> &[OsString]` - Return the remaining arguments as a slice.

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## lexopt::ValueExt

*Trait*

An optional extension trait with methods for parsing [`OsString`]s.

They may fail in two cases:
- The value cannot be decoded because it's invalid unicode
  ([`Error::NonUnicodeValue`])
- The value can be decoded, but parsing fails ([`Error::ParsingFailed`])

If parsing fails the error will be wrapped in lexopt's own [`Error`] type.

**Methods:**

- `parse`: Decode the value and parse it using [`FromStr`].
- `parse_with`: Decode the value and parse it using a custom function.
- `string`: Convert the `OsString` into a [`String`] if it's valid Unicode.



## lexopt::ValuesIter

*Struct*

An iterator for multiple option-arguments, returned by [`Parser::values`].

It's guaranteed to yield at least one value.

**Generic Parameters:**
- 'a

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## Module: prelude

A small prelude for processing arguments.

It allows you to write `Short`/`Long`/`Value` without an [`Arg`] prefix
and adds convenience methods to [`OsString`].

If this is used it's best to import it inside a function, not in module
scope:
```
# struct Args;
fn parse_args() -> Result<Args, lexopt::Error> {
    use lexopt::prelude::*;
    // ...
    # Ok(Args)
}
```



