pub mod memory;
pub mod sqlite;

pub use memory::MemoryTaskRepo;
pub use sqlite::SqliteTaskRepo;

use chrono::{DateTime, TimeDelta, Utc};

/// Returns a timestamp strictly later than `previous`, even when the system
/// clock has coarse resolution.
pub(crate) fn next_updated_at(previous: DateTime<Utc>) -> DateTime<Utc> {
    let now = Utc::now();

    if now > previous {
        now
    } else {
        previous + TimeDelta::microseconds(1)
    }
}
