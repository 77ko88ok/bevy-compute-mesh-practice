# hashbrown

This crate is a Rust port of Google's high-performance [SwissTable] hash
map, adapted to make it a drop-in replacement for Rust's standard `HashMap`
and `HashSet` types.

The original C++ version of [SwissTable] can be found [here], and this
[CppCon talk] gives an overview of how the algorithm works.

[SwissTable]: https://abseil.io/blog/20180927-swisstables
[here]: https://github.com/abseil/abseil-cpp/blob/master/absl/container/internal/raw_hash_set.h
[CppCon talk]: https://www.youtube.com/watch?v=ncHmEUmJZf4

## Modules

### [`hashbrown`](hashbrown.md)

*1 enum, 1 trait, 1 type alias, 3 modules*

### [`map`](map.md)

*15 structs, 2 enums*

### [`map::HashMap`](map/HashMap.md)

*10 functions*

### [`raw::alloc::inner`](raw/alloc/inner.md)

*1 struct, 1 trait*

### [`set`](set.md)

*1 enum, 11 structs*

### [`set::HashSet`](set/HashSet.md)

*7 functions*

### [`table`](table.md)

*1 enum, 11 structs*

### [`table::HashTable`](table/HashTable.md)

*6 functions*

