# Contributing

Run `bash verify.sh` before proposing changes. Include a minimal reproducer for each behavioral fix. Update [tests/engine.rs](tests/engine.rs) and describe the effect on memory use and running time.

The source and target are held in memory. The patch references a specific base and requires an independent base identifier when stored or transported.
