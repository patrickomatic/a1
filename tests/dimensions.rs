#[test]
fn dimensions_and_counts() {
    for (input, width, height, count) in [
        ("A1", Some(1), Some(1), Some(1)),
        ("$C5:A$1", Some(3), Some(5), Some(15)),
        ("B2:B2", Some(1), Some(1), Some(1)),
        ("AA:Z", Some(2), None, None),
        ("5:2", None, Some(4), None),
        ("A1:B2,B2", None, None, Some(5)),
        ("A1,B:C", None, None, None),
    ] {
        let r = a1::new(input).unwrap();
        assert_eq!(
            (r.width(), r.height(), r.cell_count()),
            (width, height, count),
            "{input}"
        );
    }
}

#[test]
fn dimensions_and_counts_check_overflow() {
    let max = usize::MAX;
    assert_eq!(a1::range((0, 0), (max, 0)).width(), None);
    assert_eq!(a1::range((0, 0), (0, max)).height(), None);
    assert_eq!(a1::range((0, 0), (max - 1, 1)).cell_count(), None);
    let parts = a1::new(&format!("A1:A{max},B1")).unwrap();
    assert_eq!(parts.cell_count(), None);
}
