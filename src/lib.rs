use std::collections::HashMap;
#[derive(Debug)]
pub enum Op {
    Copy(usize, usize),
    Add(Vec<u8>),
}
fn chunks(data: &[u8]) -> Vec<(usize, &[u8])> {
    let (mut start, mut hash) = (0, 0u64);
    let mut out = vec![];
    for (i, &b) in data.iter().enumerate() {
        hash = hash
            .wrapping_shl(1)
            .wrapping_add((1 + b as u64).wrapping_mul(0x9e3779b97f4a7c15));
        let len = i + 1 - start;
        if len >= 128 || (len >= 16 && hash & 31 == 0) || i + 1 == data.len() {
            out.push((start, &data[start..=i]));
            start = i + 1;
            hash = 0
        }
    }
    out
}
pub fn delta(base: &[u8], target: &[u8]) -> Vec<Op> {
    let idx: HashMap<_, _> = chunks(base).into_iter().map(|(i, s)| (s, i)).collect();
    let mut ops = vec![];
    for (_, s) in chunks(target) {
        if let Some(&i) = idx.get(s) {
            if let Some(Op::Copy(start, n)) = ops.last_mut() {
                if *start + *n == i {
                    *n += s.len();
                    continue;
                }
            }
            ops.push(Op::Copy(i, s.len()))
        } else if let Some(Op::Add(v)) = ops.last_mut() {
            v.extend_from_slice(s)
        } else {
            ops.push(Op::Add(s.to_vec()))
        }
    }
    ops
}
pub fn apply(base: &[u8], ops: &[Op], budget: usize) -> Option<Vec<u8>> {
    let mut out = vec![];
    for op in ops {
        let data = match op {
            Op::Copy(i, n) => base.get(*i..i.checked_add(*n)?)?,
            Op::Add(v) => v,
        };
        if data.len() > budget - out.len() {
            return None;
        }
        out.extend_from_slice(data)
    }
    Some(out)
}
