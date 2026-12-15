use chunkdelta_rs::*;
#[test]
fn mixed_edits_reconstruct_exact_bytes() {
    let mut state = 71u64;
    let mut rand = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state >> 32) as usize
    };
    for _ in 0..1000 {
        let base: Vec<_> = (0..(rand() % 8192)).map(|_| rand() as u8).collect();
        let mut target = base.clone();
        for _ in 0..12 {
            let from = rand() % (target.len() + 1);
            let to = (from + rand() % 128).min(target.len());
            target.splice(from..to, (0..(rand() % 64)).map(|_| rand() as u8));
        }
        let patch = delta(&base, &target);
        assert_eq!(apply(&base, &patch, target.len()).unwrap(), target);
        if !target.is_empty() {
            assert!(apply(&base, &patch, target.len() - 1).is_none());
        }
    }
}
