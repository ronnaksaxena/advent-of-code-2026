# advent-of-code-2026

To run
```
cd 12-1/
rustc solution.rs
./solution.rs

```

To create
```
mkdir 12-1
cd 12-1
cargo init --name day12_1
cat template.rs > 12-1/src/main.rs
```

Cargo wants this structure
```
12-1/
├── Cargo.toml
├── input.txt
└── src/
    └── main.rs

Inside cargo.toml
[package]
name = "day12-1"      # can't start with a digit, so rename
version = "0.1.0"
edition = "2021"

[dependencies]


run with
cargo run
```