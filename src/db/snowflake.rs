//! Conversions between Discord ids (`u64`) and SQLite integers (`i64`).

use crate::error::Error;

/// Converts a Discord id to its stored form.
///
/// # Errors
///
/// Returns [`Error::IdOutOfRange`] above `i64::MAX` (never the case for real snowflakes).
pub fn to_db(id: u64) -> Result<i64, Error> {
    i64::try_from(id).map_err(|_| Error::IdOutOfRange(id))
}

/// Converts a stored id back to a Discord id.
///
/// # Errors
///
/// Returns [`Error::InvalidStoredId`] for negative values.
pub fn from_db(id: i64) -> Result<u64, Error> {
    u64::try_from(id).map_err(|_| Error::InvalidStoredId(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_real_snowflakes() {
        let id = 893_236_694_466_326_538;
        assert_eq!(from_db(to_db(id).unwrap()).unwrap(), id);
    }

    #[test]
    fn rejects_out_of_range_values() {
        assert!(to_db(u64::MAX).is_err());
        assert!(from_db(-1).is_err());
    }
}
