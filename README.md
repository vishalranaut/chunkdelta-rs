# chunkdelta-rs

Transfer reordered files with fewer bytes.

Use content-defined chunk boundaries with a rolling gear hash. Match source chunks by exact bytes in a hash table, combine adjacent copy instructions, and verify every reconstructed interval against the destination buffer. An explicit output budget stops oversized patches.

## Run the checks

Use Stable Rust with Cargo and rustfmt. From the repository root run the same checks as CI.

```sh
bash verify.sh
```

## Executable example

[Source](src/lib.rs) · [Full test suite](tests/engine.rs) · [Design decision](docs/design.md)

Rebuild reordered and edited data using the original bytes and a patch. Check bounds before accepting copy instructions. The following example is the full contents of `tests/engine.rs`.

```rust
use chunkdelta_rs::*;
#[test]
fn reorder_and_edit() {
    let x: Vec<_> = (0..2048).map(|i| i as u8).collect();
    for i in 0..150 {
        let mut y = x.clone();
        y.rotate_left(i);
        y.splice(30..42, [0, 1, 2]);
        let d = delta(&x, &y);
        assert_eq!(apply(&x, &d, y.len()), Some(y.clone()));
        assert!(d.iter().any(|o| matches!(o, Op::Copy(..))));
        assert!(apply(&x, &d, 10).is_none())
    }
}
#[test]
fn invalid_range() {
    assert!(apply(&[], &[Op::Copy(usize::MAX, 1)], 9).is_none());
    assert_eq!(apply(&[], &delta(&[], &[]), 0), Some(vec![]))
}
```

## Limits

The source and target are held in memory. The patch references a specific base and requires an independent base identifier when stored or transported.

## Further work

Spill indexes to disk. See [contribution notes](CONTRIBUTING.md) and [license](LICENSE).
