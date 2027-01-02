# mzizi-written

The Mzizi parts that are written in the Mzizi language. `mz build <folder> --lib` lowers them to the Rust here, and
`pnpm mz:build` in [mzizi-registry](https://github.com/mzizi-dev/mzizi-registry) runs it. Nothing in `src/` is edited.

The source of a part is the `.mz` in `components/registry`, such as
[`card-deck.mz`](https://github.com/mzizi-dev/mzizi-registry/blob/main/components/registry/n2-primitives/card-deck.mz).

Use the parts through [`mzizi-roots`](https://crates.io/crates/mzizi-roots), beside the ones written in Rust:

```rust,ignore
use mzizi_roots::components::progress;

let bar = progress::Props {
    value: Some(40),
    ..progress::defaults("Saving your photos")
};
let html = progress::render(&bar);
```
