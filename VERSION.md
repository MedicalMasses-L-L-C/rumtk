# 0.22.0

## rumtk-core

### New Features

- Implements a `unix` specific nonblocking mechanism.
- Implements a `windows`/`platform agnostic` mechanism at the expense of `2 ms`.
- Reactivated integration tests.

### Bug Fixes

- Corrects the pipe stall bug because stdin reads are blocking by default.
- Fixed the integration tests.
- Fixed test data.

### New Dependencies

# 0.21.0

## rumtk-core

### New Features

- Added support for SQL DB
- Added support for SQLite

### Bug Fixes

### New Dependencies

- `sqlx`
