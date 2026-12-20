ntz-glob
====

Support for matching file paths against Unix shell style patterns.

## Usage

To use `ntz-glob`, add this to your `Cargo.toml`:

```toml
[dependencies]
ntz-glob = "0.60.0"
```

## Examples

Print all jpg files in /media/ and all of its subdirectories.

```rust
use ntz_ntz_glob::glob;

for entry in glob("/media/**/*.jpg").expect("Failed to read glob pattern") {
    match entry {
        Ok(path) => println!("{:?}", path.display()),
        Err(e) => println!("{:?}", e),
    }
}
```
