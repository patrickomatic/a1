use a1::{Column, A1};

#[test]
fn malformed_addresses_return_errors() {
    for input in ["é1", "A:", ":A", "$1", "$:B", "ZZZZZZZZZZZZZZZZ1"] {
        assert!(input.parse::<A1>().is_err(), "{input}");
    }
    for input in ["", "$"] {
        assert!(input.parse::<Column>().is_err());
    }
}

#[test]
fn sheet_names_round_trip() {
    for (input, name) in [
        ("'日本語'!A1", "日本語"),
        ("'O''Brien'!A1", "O'Brien"),
        ("'Sales!Q1'!A1", "Sales!Q1"),
    ] {
        let reference = input.parse::<A1>().unwrap();
        assert_eq!(reference.sheet_name.as_deref(), Some(name));
        assert_eq!(reference.to_string().parse::<A1>().unwrap(), reference);
    }
}

#[test]
fn column_indices_round_trip() {
    for x in [0, 25, 26, 701, 702, usize::MAX - 1, usize::MAX] {
        let label = Column::new(x).to_string();
        assert_eq!(label.parse::<Column>().unwrap().x, x);
    }
}

#[test]
fn containment_checks_every_target_part() {
    let parse = |s: &str| s.parse::<A1>().unwrap();
    for outer in ["A1:C3", "A:C", "1:3", "A1,B2"] {
        assert!(parse(outer).contains(&parse("A1,B2")));
        assert!(!parse(outer).contains(&parse("A1,D4")));
    }
    assert!(parse("A1").contains(&parse("A1,A1")));
    assert!(!parse("A1").contains(&parse("A1:B2,A1")));
    assert!(parse("A1:B2,D3:E4").contains(&parse("E4,A1:B2")));
}
