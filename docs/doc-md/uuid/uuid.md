**uuid**

# Module: uuid

## Contents

**Modules**

- [`fmt`](#fmt) - Adapters for alternative string formats.
- [`serde`](#serde) - Adapters for alternative `serde` formats.
- [`timestamp`](#timestamp) - Generating UUIDs from timestamps.

**Macros**

- [`uuid`](#uuid) - Parse [`Uuid`][uuid::Uuid]s from string literals at compile time.

**Structs**

- [`Uuid`](#uuid) - A Universally Unique Identifier (UUID).

**Enums**

- [`Variant`](#variant) - The reserved variants of UUIDs.
- [`Version`](#version) - The version of the UUID, denoting the generating algorithm.

**Type Aliases**

- [`Bytes`](#bytes) - A 128-bit (16 byte) buffer containing the UUID.

---

## uuid::Bytes

*Type Alias*: `[u8; 16]`

A 128-bit (16 byte) buffer containing the UUID.

# ABI

The `Bytes` type is always guaranteed to be have the same ABI as [`Uuid`].



## uuid::Uuid

*Struct*

A Universally Unique Identifier (UUID).

# Examples

Parse a UUID given in the simple format and print it as a urn:

```
# use uuid::Uuid;
# fn main() -> Result<(), uuid::Error> {
let my_uuid = Uuid::parse_str("a1a2a3a4b1b2c1c2d1d2d3d4d5d6d7d8")?;

println!("{}", my_uuid.urn());
# Ok(())
# }
```

Create a new random (V4) UUID and print it out in hexadecimal form:

```
// Note that this requires the `v4` feature enabled in the uuid crate.
# use uuid::Uuid;
# fn main() {
# #[cfg(feature = "v4")] {
let my_uuid = Uuid::new_v4();

println!("{}", my_uuid);
# }
# }
```

# Formatting

A UUID can be formatted in one of a few ways:

* [`simple`](#method.simple): `a1a2a3a4b1b2c1c2d1d2d3d4d5d6d7d8`.
* [`hyphenated`](#method.hyphenated):
  `a1a2a3a4-b1b2-c1c2-d1d2-d3d4d5d6d7d8`.
* [`urn`](#method.urn): `urn:uuid:A1A2A3A4-B1B2-C1C2-D1D2-D3D4D5D6D7D8`.
* [`braced`](#method.braced): `{a1a2a3a4-b1b2-c1c2-d1d2-d3d4d5d6d7d8}`.

The default representation when formatting a UUID with `Display` is
hyphenated:

```
# use uuid::Uuid;
# fn main() -> Result<(), uuid::Error> {
let my_uuid = Uuid::parse_str("a1a2a3a4b1b2c1c2d1d2d3d4d5d6d7d8")?;

assert_eq!(
    "a1a2a3a4-b1b2-c1c2-d1d2-d3d4d5d6d7d8",
    my_uuid.to_string(),
);
# Ok(())
# }
```

Other formats can be specified using adapter methods on the UUID:

```
# use uuid::Uuid;
# fn main() -> Result<(), uuid::Error> {
let my_uuid = Uuid::parse_str("a1a2a3a4b1b2c1c2d1d2d3d4d5d6d7d8")?;

assert_eq!(
    "urn:uuid:a1a2a3a4-b1b2-c1c2-d1d2-d3d4d5d6d7d8",
    my_uuid.urn().to_string(),
);
# Ok(())
# }
```

# Endianness

The specification for UUIDs encodes the integer fields that make up the
value in big-endian order. This crate assumes integer inputs are already in
the correct order by default, regardless of the endianness of the
environment. Most methods that accept integers have a `_le` variant (such as
`from_fields_le`) that assumes any integer values will need to have their
bytes flipped, regardless of the endianness of the environment.

Most users won't need to worry about endianness unless they need to operate
on individual fields (such as when converting between Microsoft GUIDs). The
important things to remember are:

- The endianness is in terms of the fields of the UUID, not the environment.
- The endianness is assumed to be big-endian when there's no `_le` suffix
  somewhere.
- Byte-flipping in `_le` methods applies to each integer.
- Endianness roundtrips, so if you create a UUID with `from_fields_le`
  you'll get the same values back out with `to_fields_le`.

# ABI

The `Uuid` type is always guaranteed to be have the same ABI as [`Bytes`].

**Tuple Struct**: `()`

**Methods:**

- `fn hyphenated(self: Self) -> Hyphenated` - Get a [`Hyphenated`] formatter.
- `fn as_hyphenated(self: &Self) -> &Hyphenated` - Get a borrowed [`Hyphenated`] formatter.
- `fn simple(self: Self) -> Simple` - Get a [`Simple`] formatter.
- `fn as_simple(self: &Self) -> &Simple` - Get a borrowed [`Simple`] formatter.
- `fn urn(self: Self) -> Urn` - Get a [`Urn`] formatter.
- `fn as_urn(self: &Self) -> &Urn` - Get a borrowed [`Urn`] formatter.
- `fn braced(self: Self) -> Braced` - Get a [`Braced`] formatter.
- `fn as_braced(self: &Self) -> &Braced` - Get a borrowed [`Braced`] formatter.
- `fn new_v4() -> Uuid` - Creates a random UUID.
- `fn get_variant(self: &Self) -> Variant` - Returns the variant of the UUID structure.
- `fn get_version_num(self: &Self) -> usize` - Returns the version number of the UUID.
- `fn get_version(self: &Self) -> Option<Version>` - Returns the version of the UUID.
- `fn as_fields(self: &Self) -> (u32, u16, u16, &[u8; 8])` - Returns the four field values of the UUID.
- `fn to_fields_le(self: &Self) -> (u32, u16, u16, &[u8; 8])` - Returns the four field values of the UUID in little-endian order.
- `fn as_u128(self: &Self) -> u128` - Returns a 128bit value containing the value.
- `fn to_u128_le(self: &Self) -> u128` - Returns a 128bit little-endian value containing the value.
- `fn as_u64_pair(self: &Self) -> (u64, u64)` - Returns two 64bit values containing the value.
- `fn as_bytes(self: &Self) -> &Bytes` - Returns a slice of 16 octets containing the value.
- `fn into_bytes(self: Self) -> Bytes` - Consumes self and returns the underlying byte value of the UUID.
- `fn to_bytes_le(self: &Self) -> Bytes` - Returns the bytes of the UUID in little-endian order.
- `fn is_nil(self: &Self) -> bool` - Tests if the UUID is nil (all zeros).
- `fn is_max(self: &Self) -> bool` - Tests if the UUID is max (all ones).
- `fn encode_buffer() -> [u8; 45]` - A buffer that can be used for `encode_...` calls, that is
- `fn get_timestamp(self: &Self) -> Option<Timestamp>` - If the UUID is the correct version (v1, v6, or v7) this will return
- `fn get_node_id(self: &Self) -> Option<[u8; 6]>` - If the UUID is the correct version (v1, or v6) this will return the
- `fn parse_str(input: &str) -> Result<Uuid, Error>` - Parses a `Uuid` from a string of hexadecimal digits with optional
- `fn try_parse(input: &str) -> Result<Uuid, Error>` - Parses a `Uuid` from a string of hexadecimal digits with optional
- `fn try_parse_ascii(input: &[u8]) -> Result<Uuid, Error>` - Parses a `Uuid` from a string of hexadecimal digits with optional
- `fn nil() -> Self` - The 'nil UUID' (all zeros).
- `fn max() -> Self` - The 'max UUID' (all ones).
- `fn from_fields(d1: u32, d2: u16, d3: u16, d4: &[u8; 8]) -> Uuid` - Creates a UUID from four field values.
- `fn from_fields_le(d1: u32, d2: u16, d3: u16, d4: &[u8; 8]) -> Uuid` - Creates a UUID from four field values in little-endian order.
- `fn from_u128(v: u128) -> Self` - Creates a UUID from a 128bit value.
- `fn from_u128_le(v: u128) -> Self` - Creates a UUID from a 128bit value in little-endian order.
- `fn from_u64_pair(high_bits: u64, low_bits: u64) -> Self` - Creates a UUID from two 64bit values.
- `fn from_slice(b: &[u8]) -> Result<Uuid, Error>` - Creates a UUID using the supplied bytes.
- `fn from_slice_le(b: &[u8]) -> Result<Uuid, Error>` - Creates a UUID using the supplied bytes in little endian order.
- `fn from_bytes(bytes: Bytes) -> Uuid` - Creates a UUID using the supplied bytes.
- `fn from_bytes_le(b: Bytes) -> Uuid` - Creates a UUID using the supplied bytes in little endian order.
- `fn from_bytes_ref(bytes: &Bytes) -> &Uuid` - Creates a reference to a UUID from a reference to the supplied bytes.

**Traits:** Eq, Copy

**Trait Implementations:**

- **From**
  - `fn from(non_nil: NonNilUuid) -> Self` - Converts a [`NonNilUuid`] back into a [`Uuid`].
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &NonNilUuid) -> Option<Ordering>`
- **TryFrom**
  - `fn try_from(uuid_str: &str) -> Result<Self, <Self as >::Error>`
- **From**
  - `fn from(f: Simple) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &NonNilUuid) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(f: Urn) -> Self`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **TryFrom**
  - `fn try_from(value: std::vec::Vec<u8>) -> Result<Self, <Self as >::Error>`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(f: Braced) -> Self`
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u8]`
- **AsRef**
  - `fn as_ref(self: &Self) -> &Uuid`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **From**
  - `fn from(f: Hyphenated) -> Self`
- **TryFrom**
  - `fn try_from(uuid_str: String) -> Result<Self, <Self as >::Error>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **FromStr**
  - `fn from_str(uuid_str: &str) -> Result<Self, <Self as >::Err>`



## uuid::Variant

*Enum*

The reserved variants of UUIDs.

Unlike the version field, which is a strict set of values, the variant
behaves more like a mask. Multiple bit patterns in a UUID's variant field may correspond
to the same variant value.

# References

* [Variant Field in RFC 9562](https://www.ietf.org/rfc/rfc9562.html#section-4.1)

**Variants:**
- `NCS` - Reserved by the NCS for backward compatibility.
- `RFC4122` - The variant specified in RFC9562.
- `Microsoft` - Reserved by Microsoft for backward compatibility.
- `Future` - Reserved for future expansion.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## uuid::Version

*Enum*

The version of the UUID, denoting the generating algorithm.

# References

* [Version Field in RFC 9562](https://www.ietf.org/rfc/rfc9562.html#section-4.2)

**Variants:**
- `Nil` - The "nil" (all zeros) UUID.
- `Mac` - Version 1: Timestamp and node ID.
- `Dce` - Version 2: DCE Security.
- `Md5` - Version 3: MD5 hash.
- `Random` - Version 4: Random.
- `Sha1` - Version 5: SHA-1 hash.
- `SortMac` - Version 6: Sortable Timestamp and node ID.
- `SortRand` - Version 7: Timestamp and random.
- `Custom` - Version 8: Custom.
- `Max` - The "max" (all ones) UUID.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## Module: fmt

Adapters for alternative string formats.



## Module: serde

Adapters for alternative `serde` formats.

This module contains adapters you can use with [`#[serde(with)]`](https://serde.rs/field-attrs.html#with)
to change the way a [`Uuid`](../struct.Uuid.html) is serialized
and deserialized.



## Module: timestamp

Generating UUIDs from timestamps.

Timestamps are used in a few UUID versions as a source of decentralized
uniqueness (as in versions 1 and 6), and as a way to enable sorting (as
in versions 6 and 7). Timestamps aren't encoded the same way by all UUID
versions so this module provides a single [`Timestamp`] type that can
convert between them.

# Timestamp representations in UUIDs

Versions 1 and 6 UUIDs use a bespoke timestamp that consists of the
number of 100ns ticks since `1582-10-15 00:00:00`, along with
a counter value to avoid duplicates.

Version 7 UUIDs use a more standard timestamp that consists of the
number of millisecond ticks since the Unix epoch (`1970-01-01 00:00:00`).

# References

* [UUID Version 1 in RFC 9562](https://www.ietf.org/rfc/rfc9562.html#section-5.1)
* [UUID Version 7 in RFC 9562](https://www.ietf.org/rfc/rfc9562.html#section-5.7)
* [Timestamp Considerations in RFC 9562](https://www.ietf.org/rfc/rfc9562.html#section-6.1)



## uuid::uuid

*Declarative Macro*

Parse [`Uuid`][uuid::Uuid]s from string literals at compile time.

## Usage

This macro transforms the string literal representation of a
[`Uuid`][uuid::Uuid] into the bytes representation, raising a compilation
error if it cannot properly be parsed.

## Examples

Setting a global constant:

```
# use uuid::{uuid, Uuid};
pub const SCHEMA_ATTR_CLASS: Uuid = uuid!("00000000-0000-0000-0000-ffff00000000");
pub const SCHEMA_ATTR_UUID: Uuid = uuid!("00000000-0000-0000-0000-ffff00000001");
pub const SCHEMA_ATTR_NAME: Uuid = uuid!("00000000-0000-0000-0000-ffff00000002");
```

Defining a local variable:

```
# use uuid::uuid;
let uuid = uuid!("urn:uuid:F9168C5E-CEB2-4faa-B6BF-329BF39FA1E4");
```
Using a const variable:
```
# use uuid::uuid;
const UUID_STR: &str = "12345678-1234-5678-1234-567812345678";
let UUID = uuid!(UUID_STR);
```

[uuid::Uuid]: https://docs.rs/uuid/*/uuid/struct.Uuid.html

```rust
macro_rules! uuid {
    ($uuid:expr) => { ... };
}
```



