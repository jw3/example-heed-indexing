example lmdb index
===

Example generation of an index db and crud interface for a type.

The `Indexed` proc macro generates indexing capability for arbitrary type. It requires a field to be annotated as the
unique id for the type with `#[primary_key].

```rust
#[derive(Debug, Clone, Serialize, Deserialize, Indexed)]
struct User {
    #[primary_key]
    id: u32,

    #[index(name = "custom_named_idx")]
    username: String,

    #[index]
    email: String,

    #[index]
    age: u32,

    bio: String,
}
```
