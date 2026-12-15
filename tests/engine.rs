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
