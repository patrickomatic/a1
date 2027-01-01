use crate::{Address, RangeOrCell};

fn ordered<T: Ord>(a: T, b: T) -> (T, T) {
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

// None represents a whole axis. Report an empty overlap separately.
fn clip<T: Ord>(a: Option<(T, T)>, b: Option<(T, T)>) -> Result<Option<(T, T)>, ()> {
    match (a, b) {
        (Some((l, r)), Some((start, end))) => {
            let lo = l.max(start);
            let hi = r.min(end);
            if lo > hi {
                Err(())
            } else {
                Ok(Some((lo, hi)))
            }
        }
        (axis, None) | (None, axis) => Ok(axis),
    }
}

impl RangeOrCell {
    /// Order each axis independently, keeping absolute markers with their coordinates.
    pub fn normalized(&self) -> Self {
        match self {
            Self::Cell(a) => Self::Cell(*a),
            Self::Range { from, to } => {
                let (left, right) = ordered(from.column, to.column);
                let (top, bottom) = ordered(from.row, to.row);
                Self::Range {
                    from: Address {
                        column: left,
                        row: top,
                    },
                    to: Address {
                        column: right,
                        row: bottom,
                    },
                }
            }
            Self::ColumnRange { from, to } => {
                let (from, to) = ordered(*from, *to);
                Self::ColumnRange { from, to }
            }
            Self::RowRange { from, to } => {
                let (from, to) = ordered(*from, *to);
                Self::RowRange { from, to }
            }
            Self::NonContiguous(parts) => {
                Self::NonContiguous(parts.iter().map(Self::normalized).collect())
            }
        }
    }

    /// Test for a shared cell, stopping at the first overlapping pair of parts.
    pub fn intersects(&self, other: &Self) -> bool {
        self.visit_intersections(other, &mut |_| true)
    }

    /// Return normalized pairwise overlaps in input order, retaining repeated cells.
    /// A single shared cell is returned as a cell. Disjoint inputs return None.
    pub fn intersection(&self, other: &Self) -> Option<Self> {
        let mut parts = Vec::new();
        self.visit_intersections(other, &mut |part| {
            parts.push(part);
            false
        });
        match parts.len() {
            0 => None,
            1 => parts.pop(),
            _ => Some(Self::NonContiguous(parts)),
        }
    }

    // A true return from the visitor stops traversal without expanding ranges into cells.
    fn visit_intersections(&self, other: &Self, visit: &mut impl FnMut(Self) -> bool) -> bool {
        if let Self::NonContiguous(parts) = self {
            return parts.iter().any(|p| p.visit_intersections(other, visit));
        }
        if let Self::NonContiguous(parts) = other {
            return parts.iter().any(|p| self.visit_intersections(p, visit));
        }
        let axes = |r: &Self| match r {
            Self::Cell(a) => (Some((a.column, a.column)), Some((a.row, a.row))),
            Self::Range { from, to } => (
                Some(ordered(from.column, to.column)),
                Some(ordered(from.row, to.row)),
            ),
            Self::ColumnRange { from, to } => (Some(ordered(*from, *to)), None),
            Self::RowRange { from, to } => (None, Some(ordered(*from, *to))),
            Self::NonContiguous(_) => unreachable!(),
        };
        let (x, y) = axes(self);
        let (other_x, other_y) = axes(other);
        let (Ok(cols), Ok(rows)) = (clip(x, other_x), clip(y, other_y)) else {
            return false;
        };
        visit(match (cols, rows) {
            (Some((left, right)), Some((top, bottom))) => {
                let from = Address {
                    column: left,
                    row: top,
                };
                let to = Address {
                    column: right,
                    row: bottom,
                };
                if from == to {
                    Self::Cell(from)
                } else {
                    Self::Range { from, to }
                }
            }
            (Some((from, to)), None) => Self::ColumnRange { from, to },
            (None, Some((from, to))) => Self::RowRange { from, to },
            (None, None) => unreachable!(),
        })
    }
}
