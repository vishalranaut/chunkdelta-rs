# Synchronization

## Goal

Transfer reordered files with fewer bytes.

## Decision

Use content-defined chunk boundaries with a rolling gear hash. Match source chunks by exact bytes in a hash table, combine adjacent copy instructions, and verify every reconstructed interval against the destination buffer. An explicit output budget stops oversized patches.

## Constraints

The source and target are held in memory. The patch references a specific base and requires an independent base identifier when stored or transported.

## Verification

Rebuild reordered and edited data using the original bytes and a patch. Check bounds before accepting copy instructions. Run [the checks](../tests/engine.rs) with `bash verify.sh`. The optional `bash benchmark.sh` measures the full verification cycle, including tool startup and compilation where applicable.
