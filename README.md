# advent-of-code-2026

One Cargo workspace, one crate per part. Layout:

```
12-1/
├── part-1/
│   ├── Cargo.toml
│   ├── input.txt
│   └── src/main.rs
└── part-2/
```

## Add a new part

From the repo root:

```
cargo new 12-3/part-1 --name day12_3_part1
cp template.rs 12-3/part-1/src/main.rs
```

Then add the path to `members` in the root `Cargo.toml`:

```toml
members = ["12-1/part-1", "12-1/part-2", "12-3/part-1"]
```

Package names must be unique across the workspace, so include the day and part in `--name`.

Put the puzzle input at `12-3/part-1/input.txt`.

## Run

`input.txt` is read relative to the current directory, so run from inside the crate:

```
cd 12-3/part-1
cargo run
```

Or from the root, if `input.txt` is there or the path is adjusted:

```
cargo run -p day12_3_part1
```
