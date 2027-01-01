//! # RangeOrCell
//!
//! Parsing and displaying a cell value (which can pretty much always be either a cell or a range).
//!
use crate::{Address, Column, Index, Row, A1};

mod display;
mod from_str;
mod geometry;
mod into;
mod into_iterator;
pub mod iterator;

#[cfg_attr(
    feature = "rkyv",
    derive(rkyv::Archive, rkyv::Deserialize, rkyv::Serialize)
)]
#[cfg_attr(
    feature = "rkyv",
    rkyv(serialize_bounds(
    __S: rkyv::ser::Writer + rkyv::ser::Allocator,
    __S::Error: rkyv::rancor::Source,
)))]
#[cfg_attr(
    feature = "rkyv",
    rkyv(deserialize_bounds(__D::Error: rkyv::rancor::Source))
)]
#[cfg_attr(feature = "rkyv", rkyv(bytecheck(
    bounds(__C: rkyv::validation::ArchiveContext)
)))]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[derive(Clone, Debug, PartialEq)]
pub enum RangeOrCell {
    /// Just a single cell
    Cell(Address),

    /// A range between two columns
    ///
    /// * `from` - Where the range begins
    /// * `to` - Where the range ends
    ColumnRange { from: Column, to: Column },

    /// A set of cells and ranges
    ///
    /// Note: `rkyv` requires that we add the `omit_bounds` for anything self-referential.
    NonContiguous(#[cfg_attr(feature = "rkyv", rkyv(omit_bounds))] Vec<Self>),

    /// A range between two positions
    ///
    /// * `from` - Where the range begins
    /// * `to` - Where the range ends
    Range { from: Address, to: Address },

    /// A range between two rows
    ///
    /// * `from` - Where the range begins
    /// * `to` - Where the range ends
    RowRange { from: Row, to: Row },
}

impl RangeOrCell {
    /// Inclusive column count, or None for whole rows, multiple parts or overflow.
    pub fn width(&self) -> Option<usize> {
        match self {
            Self::Cell(_) => Some(1),
            Self::Range { from, to } => from.column.x.abs_diff(to.column.x).checked_add(1),
            Self::ColumnRange { from, to } => from.x.abs_diff(to.x).checked_add(1),
            Self::RowRange { .. } | Self::NonContiguous(_) => None,
        }
    }

    /// Inclusive row count, or None for whole columns, multiple parts or overflow.
    pub fn height(&self) -> Option<usize> {
        match self {
            Self::Cell(_) => Some(1),
            Self::Range { from, to } => from.row.y.abs_diff(to.row.y).checked_add(1),
            Self::RowRange { from, to } => from.y.abs_diff(to.y).checked_add(1),
            Self::ColumnRange { .. } | Self::NonContiguous(_) => None,
        }
    }

    /// Sum the cells in each part, including repeated cells.
    /// Returns None if any part is unbounded or the count overflows.
    pub fn cell_count(&self) -> Option<usize> {
        match self {
            Self::NonContiguous(parts) => parts
                .iter()
                .try_fold(0usize, |sum, part| sum.checked_add(part.cell_count()?)),
            _ => self.width()?.checked_mul(self.height()?),
        }
    }

    /// Create a `RangeOrCell::ColumnRange` at the given `x` index
    pub fn column<C: Into<Column>>(x: C) -> Self {
        // Column -> RangeOrCell::ColumnRange
        x.into().into()
    }

    /// Create a `RangeOrCell::ColumnRange` between two columns.
    pub fn column_range<C: Into<Column>>(xa: C, xb: C) -> Self {
        Self::ColumnRange {
            from: xa.into(),
            to: xb.into(),
        }
    }

    /// Create a `RangeOrCell::Range` between two addresses.
    pub fn range<A: Into<Address>>(aa: A, ab: A) -> Self {
        Self::Range {
            from: aa.into(),
            to: ab.into(),
        }
    }

    /// Create a `RangeOrCell::RowRange` at the given `y` index
    pub fn row<R: Into<Row>>(y: R) -> Self {
        // Row -> RangeOrCell::RowRange
        y.into().into()
    }

    /// Create a `RangeOrCell::RowRange` between two rows.
    pub fn row_range<R: Into<Row>>(ya: R, yb: R) -> Self {
        Self::RowRange {
            from: ya.into(),
            to: yb.into(),
        }
    }

    /// Each part of a non-contiguous target must fit in some part of this reference.
    pub fn contains(&self, other: &Self) -> bool {
        use RangeOrCell::*;
        match (self, other) {
            (_, NonContiguous(parts)) => parts.iter().all(|part| self.contains(part)),
            (NonContiguous(parts), _) => parts.iter().any(|part| part.contains(other)),
            (Cell(a), Cell(b)) => a == b,
            (ColumnRange { from, to }, Cell(a)) => a.column.is_between(from, to),
            (RowRange { from, to }, Cell(a)) => a.row.is_between(from, to),
            (Range { from, to }, Cell(a)) => a.is_between(from, to),
            (ColumnRange { from, to }, ColumnRange { from: a, to: b }) => {
                a.is_between(from, to) && b.is_between(from, to)
            }
            (RowRange { from, to }, RowRange { from: a, to: b }) => {
                a.is_between(from, to) && b.is_between(from, to)
            }
            (ColumnRange { .. } | RowRange { .. } | Range { .. }, Range { from, to }) => {
                self.contains(&Cell(*from)) && self.contains(&Cell(*to))
            }
            _ => false,
        }
    }

    pub fn shift_down(self, rows: usize) -> Self {
        match self {
            Self::Cell(a) => Self::Cell(a.shift_down(rows)),

            // column ranges don't really do anything by shifting down
            Self::ColumnRange { .. } => self,

            Self::NonContiguous(range_or_cells) => Self::NonContiguous(
                range_or_cells
                    .into_iter()
                    .map(|r| r.shift_down(rows))
                    .collect(),
            ),

            Self::Range { from, to } => Self::Range {
                from: from.shift_down(rows),
                to: to.shift_down(rows),
            },

            Self::RowRange { from, to } => Self::RowRange {
                from: from.shift_down(rows),
                to: to.shift_down(rows),
            },
        }
    }

    pub fn shift_left(self, columns: usize) -> Self {
        match self {
            Self::Cell(a) => Self::Cell(a.shift_left(columns)),

            Self::ColumnRange { to, from } => Self::ColumnRange {
                from: from.shift_left(columns),
                to: to.shift_left(columns),
            },

            Self::NonContiguous(range_or_cells) => Self::NonContiguous(
                range_or_cells
                    .into_iter()
                    .map(|r| r.shift_left(columns))
                    .collect(),
            ),

            Self::Range { from, to } => Self::Range {
                from: from.shift_left(columns),
                to: to.shift_left(columns),
            },

            // row ranges don't really do anything by shifting left
            Self::RowRange { .. } => self,
        }
    }

    pub fn shift_right(self, columns: usize) -> Self {
        match self {
            Self::Cell(a) => Self::Cell(a.shift_right(columns)),

            Self::ColumnRange { to, from } => Self::ColumnRange {
                from: from.shift_right(columns),
                to: to.shift_right(columns),
            },

            Self::NonContiguous(range_or_cells) => Self::NonContiguous(
                range_or_cells
                    .into_iter()
                    .map(|r| r.shift_right(columns))
                    .collect(),
            ),

            Self::Range { from, to } => Self::Range {
                from: from.shift_right(columns),
                to: to.shift_right(columns),
            },

            // row ranges don't do anything by shifting left
            Self::RowRange { .. } => self,
        }
    }

    pub fn shift_up(self, rows: usize) -> Self {
        match self {
            Self::Cell(a) => Self::Cell(a.shift_up(rows)),

            // column ranges don't do anything by shifting up
            Self::ColumnRange { .. } => self,

            Self::NonContiguous(range_or_cells) => Self::NonContiguous(
                range_or_cells
                    .into_iter()
                    .map(|r| r.shift_up(rows))
                    .collect(),
            ),

            Self::Range { from, to } => Self::Range {
                from: from.shift_up(rows),
                to: to.shift_up(rows),
            },

            Self::RowRange { from, to } => Self::RowRange {
                from: from.shift_up(rows),
                to: to.shift_up(rows),
            },
        }
    }

    /// Set the `x` component of the underlying `RangeOrCell`.  Depending on the variant of the
    /// enum the rules will be different
    pub fn with_x(self, x: Index) -> Self {
        match self {
            Self::Cell(a) => Self::Cell(a.with_x(x)),

            // a column range with a different x just becomes that range.  For example B:D being
            // set to C will just become C:C
            Self::ColumnRange { from, to } => Self::ColumnRange {
                from: from.with_x(x),
                to: to.with_x(x),
            },

            Self::NonContiguous(range_or_cells) => {
                Self::NonContiguous(range_or_cells.into_iter().map(|r| r.with_x(x)).collect())
            }

            Self::Range { from, to } => Self::Range {
                from: from.with_x(x),
                to: to.with_x(x),
            },

            // a row range has a y and we're setting an x.  which means we ended up with an X/Y
            // which is just a normal `Range`
            Self::RowRange { from, to } => Self::Range {
                from: Address::new(x, from.y),
                to: Address::new(x, to.y),
            },
        }
    }

    pub fn with_y(&self, y: usize) -> Self {
        match self {
            Self::Cell(a) => Self::Cell(a.with_y(y)),

            // a column range has an x and we're setting an y.  which means we ended up with an X/Y
            // which is just a normal `Range`
            Self::ColumnRange { from, to } => Self::Range {
                from: Address::new(from.x, y),
                to: Address::new(to.x, y),
            },

            Self::NonContiguous(range_or_cells) => {
                Self::NonContiguous(range_or_cells.iter().map(|r| r.with_y(y)).collect())
            }

            Self::Range { from, to } => Self::Range {
                from: from.with_y(y),
                to: to.with_y(y),
            },

            Self::RowRange { from, to } => Self::RowRange {
                from: from.with_y(y),
                to: to.with_y(y),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn contains_cell() {
        assert!(RangeOrCell::Cell((0, 0).into()).contains(&RangeOrCell::Cell((0, 0).into())));

        assert!(
            !RangeOrCell::Cell((0, 0).into()).contains(&RangeOrCell::Range {
                from: (0, 0).into(),
                to: (10, 10).into()
            })
        );
    }

    #[test]
    fn contains_column_range() {
        let col_range = RangeOrCell::ColumnRange {
            from: 0.into(),
            to: 5.into(),
        };

        assert!(col_range.contains(&RangeOrCell::Cell((1, 1).into())));
        assert!(col_range.contains(&RangeOrCell::Cell((0, 0).into())));
        assert!(col_range.contains(&RangeOrCell::ColumnRange {
            from: 1.into(),
            to: 1.into()
        }));

        // the contained region is too big (overlaps it)
        assert!(!col_range.contains(&RangeOrCell::Range {
            from: (0, 0).into(),
            to: (10, 10).into()
        }));
        assert!(!col_range.contains(&RangeOrCell::RowRange {
            from: 0.into(),
            to: 10.into()
        }));
        assert!(!col_range.contains(&RangeOrCell::Cell((100, 100).into())));
    }

    #[test]
    fn contains_range() {
        let range = RangeOrCell::Range {
            from: (0, 0).into(),
            to: (5, 5).into(),
        };

        assert!(range.contains(&RangeOrCell::Cell((1, 1).into())));
        assert!(range.contains(&RangeOrCell::Cell((0, 0).into())));

        // the contained region is too big (overlaps it)
        assert!(!range.contains(&RangeOrCell::Range {
            from: (0, 0).into(),
            to: (10, 10).into()
        }));
        assert!(!range.contains(&RangeOrCell::RowRange {
            from: 1.into(),
            to: 1.into()
        }));
        assert!(!range.contains(&RangeOrCell::ColumnRange {
            from: 0.into(),
            to: 10.into()
        }));
        assert!(!range.contains(&RangeOrCell::Cell((100, 100).into())));
    }

    #[test]
    fn contains_row_range() {
        let row_range = RangeOrCell::RowRange {
            from: 0.into(),
            to: 5.into(),
        };

        assert!(row_range.contains(&RangeOrCell::Cell((1, 1).into())));
        assert!(row_range.contains(&RangeOrCell::Cell((0, 0).into())));
        assert!(row_range.contains(&RangeOrCell::RowRange {
            from: 1.into(),
            to: 1.into()
        }));

        // the contained region is too big (overlaps it)
        assert!(!row_range.contains(&RangeOrCell::Range {
            from: (0, 0).into(),
            to: (10, 10).into()
        }));
        assert!(!row_range.contains(&RangeOrCell::ColumnRange {
            from: 0.into(),
            to: 10.into()
        }));
        assert!(!row_range.contains(&RangeOrCell::Cell((100, 100).into())));
    }

    #[test]
    fn shift_down_cell() {
        assert_eq!(
            RangeOrCell::Cell((10, 10).into()).shift_down(5),
            RangeOrCell::Cell((10, 15).into())
        );
    }

    #[test]
    fn shift_down_non_contiguous() {
        assert_eq!(
            RangeOrCell::NonContiguous(vec![
                RangeOrCell::ColumnRange {
                    from: 5.into(),
                    to: 10.into()
                },
                RangeOrCell::Range {
                    from: (5, 5).into(),
                    to: (10, 10).into()
                },
            ])
            .shift_down(55),
            RangeOrCell::NonContiguous(vec![
                RangeOrCell::ColumnRange {
                    from: 5.into(),
                    to: 10.into()
                },
                RangeOrCell::Range {
                    from: (5, 60).into(),
                    to: (10, 65).into()
                },
            ])
        );
    }

    #[test]
    fn shift_down_range() {
        assert_eq!(
            RangeOrCell::Range {
                from: (0, 0).into(),
                to: (5, 5).into()
            }
            .shift_down(5),
            RangeOrCell::Range {
                from: (0, 5).into(),
                to: (5, 10).into()
            }
        );
    }

    #[test]
    fn shift_down_row_range() {
        assert_eq!(
            RangeOrCell::RowRange {
                from: 0.into(),
                to: 5.into()
            }
            .shift_down(5),
            RangeOrCell::RowRange {
                from: 5.into(),
                to: 10.into()
            }
        );
    }

    #[test]
    fn shift_left_cell() {
        assert_eq!(
            RangeOrCell::Cell((10, 10).into()).shift_left(5),
            RangeOrCell::Cell((5, 10).into())
        );
    }

    #[test]
    fn shift_left_range() {
        assert_eq!(
            RangeOrCell::Range {
                from: (10, 10).into(),
                to: (15, 15).into()
            }
            .shift_left(5),
            RangeOrCell::Range {
                from: (5, 10).into(),
                to: (10, 15).into()
            }
        );
    }

    #[test]
    fn shift_left_column_range() {
        assert_eq!(
            RangeOrCell::ColumnRange {
                from: 10.into(),
                to: 15.into()
            }
            .shift_left(5),
            RangeOrCell::ColumnRange {
                from: 5.into(),
                to: 10.into()
            }
        );
    }

    #[test]
    fn shift_right_cell() {
        assert_eq!(
            RangeOrCell::Cell((10, 10).into()).shift_right(5),
            RangeOrCell::Cell((15, 10).into())
        );
    }

    #[test]
    fn shift_right_range() {
        assert_eq!(
            RangeOrCell::Range {
                from: (10, 10).into(),
                to: (15, 15).into()
            }
            .shift_right(5),
            RangeOrCell::Range {
                from: (15, 10).into(),
                to: (20, 15).into()
            }
        );
    }

    #[test]
    fn shift_right_column_range() {
        assert_eq!(
            RangeOrCell::ColumnRange {
                from: 10.into(),
                to: 15.into()
            }
            .shift_right(5),
            RangeOrCell::ColumnRange {
                from: 15.into(),
                to: 20.into()
            }
        );
    }

    #[test]
    fn shift_up_cell() {
        assert_eq!(
            RangeOrCell::Cell((10, 10).into()).shift_up(5),
            RangeOrCell::Cell((10, 5).into())
        );
    }

    #[test]
    fn shift_up_range() {
        assert_eq!(
            RangeOrCell::Range {
                from: (50, 50).into(),
                to: (55, 55).into()
            }
            .shift_up(5),
            RangeOrCell::Range {
                from: (50, 45).into(),
                to: (55, 50).into()
            }
        );
    }

    #[test]
    fn shift_up_row_range() {
        assert_eq!(
            RangeOrCell::RowRange {
                from: 25.into(),
                to: 50.into()
            }
            .shift_up(5),
            RangeOrCell::RowRange {
                from: 20.into(),
                to: 45.into()
            }
        );
    }

    #[test]
    fn with_x_cell() {
        assert_eq!(
            RangeOrCell::Cell((10, 10).into()).with_x(5),
            RangeOrCell::Cell((5, 10).into())
        );
    }

    #[test]
    fn with_x_column_range() {
        assert_eq!(
            RangeOrCell::ColumnRange {
                from: 5.into(),
                to: 10.into()
            }
            .with_x(55),
            RangeOrCell::ColumnRange {
                from: 55.into(),
                to: 55.into()
            }
        );
    }

    #[test]
    fn with_x_non_contiguous() {
        assert_eq!(
            RangeOrCell::NonContiguous(vec![
                RangeOrCell::ColumnRange {
                    from: 5.into(),
                    to: 10.into()
                },
                RangeOrCell::Range {
                    from: (5, 5).into(),
                    to: (10, 10).into()
                },
            ])
            .with_x(55),
            RangeOrCell::NonContiguous(vec![
                RangeOrCell::ColumnRange {
                    from: 55.into(),
                    to: 55.into()
                },
                RangeOrCell::Range {
                    from: (55, 5).into(),
                    to: (55, 10).into()
                },
            ])
        );
    }

    #[test]
    fn with_x_range() {
        assert_eq!(
            RangeOrCell::Range {
                from: (5, 5).into(),
                to: (10, 10).into()
            }
            .with_x(55),
            RangeOrCell::Range {
                from: (55, 5).into(),
                to: (55, 10).into()
            }
        );
    }

    #[test]
    fn with_x_row_range() {
        assert_eq!(
            RangeOrCell::RowRange {
                from: 5.into(),
                to: 10.into()
            }
            .with_x(55),
            RangeOrCell::Range {
                from: (55, 5).into(),
                to: (55, 10).into()
            }
        );
    }

    #[test]
    fn with_y_cell() {
        assert_eq!(
            RangeOrCell::Cell((10, 10).into()).with_y(5),
            RangeOrCell::Cell((10, 5).into())
        );
    }

    #[test]
    fn with_y_column_range() {
        assert_eq!(
            RangeOrCell::ColumnRange {
                from: 5.into(),
                to: 10.into()
            }
            .with_y(55),
            RangeOrCell::Range {
                from: (5, 55).into(),
                to: (10, 55).into()
            }
        );
    }

    #[test]
    fn with_y_non_contiguous() {
        assert_eq!(
            RangeOrCell::NonContiguous(vec![
                RangeOrCell::ColumnRange {
                    from: 5.into(),
                    to: 10.into()
                },
                RangeOrCell::Range {
                    from: (5, 5).into(),
                    to: (10, 10).into()
                },
            ])
            .with_y(55),
            RangeOrCell::NonContiguous(vec![
                RangeOrCell::Range {
                    from: (5, 55).into(),
                    to: (10, 55).into()
                },
                RangeOrCell::Range {
                    from: (5, 55).into(),
                    to: (10, 55).into()
                },
            ])
        );
    }

    #[test]
    fn with_y_range() {
        assert_eq!(
            RangeOrCell::Range {
                from: (5, 5).into(),
                to: (10, 10).into()
            }
            .with_y(55),
            RangeOrCell::Range {
                from: (5, 55).into(),
                to: (10, 55).into()
            }
        );
    }

    #[test]
    fn with_y_row_range() {
        assert_eq!(
            RangeOrCell::RowRange {
                from: 5.into(),
                to: 10.into()
            }
            .with_y(55),
            RangeOrCell::RowRange {
                from: 55.into(),
                to: 55.into()
            }
        );
    }
}
