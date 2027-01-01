use a1::new;

#[test]
fn normalized_preserves_markers_and_parts() {
    let r = new("Sheet!$C1:A$3,D:B,5:2,C3").unwrap();
    let n = r.normalized();
    assert_eq!(n.to_string(), "Sheet!A1:$C$3, B:D, 2:5, C3");
    assert_eq!(new(&n.to_string()).unwrap(), n);
    assert_eq!(n.normalized().to_string(), n.to_string());
    assert!(new("C1:A3").unwrap().contains(&new("B2").unwrap()));
}

#[test]
fn shared_cells() {
    for (a, b, expected) in [
        ("C1:A3", "B2:D5", "B2:C3"),
        ("A1:B2", "B2:C3", "B2"),
        ("Sheet!A1", "Sheet!A1:B2", "Sheet!A1"),
        ("D:B", "4:2", "B2:D4"),
        ("D:B", "C:F", "C:D"),
        ("2:5", "5:7", "5:5"),
        ("A1:C3", "B:B", "B1:B3"),
        ("A1:C3", "2:3", "A2:C3"),
        ("A1,B2:C3", "A1:B2,C3", "A1, B2, C3"),
        ("A1,A1", "A1", "A1, A1"),
    ] {
        let (a, b) = (new(a).unwrap(), new(b).unwrap());
        for (l, r) in [(&a, &b), (&b, &a)] {
            assert!(l.intersects(r));
            assert_eq!(l.intersection(r).unwrap().to_string(), expected);
        }
    }
}

#[test]
fn disjoint_references() {
    for (a, b) in [
        ("A1", "B1"),
        ("A:B", "C:D"),
        ("A1,B3", "2:2"),
        ("Sheet!A1", "A1"),
        ("X!A1", "Y!A1"),
    ] {
        let (a, b) = (new(a).unwrap(), new(b).unwrap());
        assert!(!a.intersects(&b));
        assert!(a.intersection(&b).is_none());
    }
}
