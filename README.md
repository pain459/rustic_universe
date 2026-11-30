# rustic_universe

Implementations of different ideas in Rust.

## Layout

Each subfolder is one self-contained idea, implemented as its own Cargo crate:

```
rustic_universe/
├── Cargo.toml          # workspace root (empty member list)
└── <idea-name>/        # one folder = one idea
    ├── Cargo.toml      # crate manifest (workspace member)
    ├── src/
    │   └── main.rs     # the idea, runnable with `cargo run -p <idea-name>`
    └── README.md       # what the idea is and how to run it
```

## Adding a new idea

1. Create a folder named after the idea, e.g. `fibonacci/`.
2. Add a crate manifest:

   ```toml
   [package]
   name = "fibonacci"
   version = "0.1.0"
   edition = "2021"
   ```

3. Add the folder to `members` in the root `Cargo.toml` (alphabetical order).
4. Implement the idea in `src/main.rs` (or `src/lib.rs` + `examples/` if it's a library).
5. Add a short `README.md` in the folder explaining the idea and how to run it.

## Running

From the repo root:

```sh
cargo run -p <idea-name>     # run one idea
cargo test -p <idea-name>    # test one idea
cargo build --workspace      # build everything
```

## Conventions

- One idea per folder; keep ideas independent (no cross-crate dependencies unless the idea requires it).
- No `unsafe` code (enforced by workspace lints).
- Keep each idea small and readable — the point is the idea, not the scale.
