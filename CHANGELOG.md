# v1.1.0

## Features

* Add `width`, `height`, and `cell_count` to `A1` and `RangeOrCell`.
* Add `normalized`, `intersects`, and `intersection` with examples in the crate documentation.

## Bugfixes

* Handle Unicode sheet names, escape apostrophes, and parse formatted comma-separated references.
* Reject malformed and overflowing columns and format large column indices exactly.
* Fix containment for non-contiguous references and ranges with reversed axes.

# v1.0.3

## Changes

* Refresh locked dependencies, including `serde` 1.0.230 and `rkyv` 0.8.18.

# v1.0.2

## Changes

* Update dependencies

# v0.6.2

## Features

* Upgrade to `rkyv` `v0.7.44`

## Features

* Update dependencies

## Bugfixes

* Fix `rkyv` support

# v0.6.0

## Features

* Support for `rkyv` (via the `"rkyv"` feature).

## **Breaking Changes**

* Support for `serde` is now behind a feature (`"serde"`)

# v0.5.0

## **Breaking Changes**

* The quoting rules for a sheet with a single quote in it changes from `'Foo \'bar\''!A1` to
  `'Foo ''bar'''!A1`.  This matches how it works in popular spreadsheet programs

# v0.4.3

## Features

* `IntoIterator` for `A1` and `RangeForCell`
* support for parsing quoted sheet names (i.e., `'My Spreadsheet'!A1`)

## **Breaking Changes**

* `A1Iterator` no longer has a lifetime

# v0.4.2

* implement `Display` for `Error`
