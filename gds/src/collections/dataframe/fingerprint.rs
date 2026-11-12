//! A content fingerprint for a DataFrame.
//!
//! The End:Beginning dyad of a stage is stated as fingerprints: the End of one stage
//! is the fingerprint of the appearance it concluded, and the Beginning of the next is
//! the fingerprint of the source it started from. They are equal exactly when the
//! next stage began from what the last one produced.

use sha2::{Digest, Sha256};

use crate::collections::dataframe::GDSDataFrame;

impl GDSDataFrame {
    /// SHA-256, in hex, over the column names and dtypes and every value in row
    /// order. It depends on the content, not on how the frame is stored: the same
    /// data read back from Parquet has the same fingerprint.
    pub fn fingerprint(&self) -> String {
        let frame = self.dataframe();
        let mut hasher = Sha256::new();
        for column in frame.columns() {
            hasher.update(format!("{}:{}\n", column.name(), column.dtype()).as_bytes());
        }
        for row in 0..frame.height() {
            for column in frame.columns() {
                match column.get(row) {
                    Ok(value) => hasher.update(value.to_string().as_bytes()),
                    Err(_) => hasher.update(b"\x00unreadable"),
                }
                hasher.update(b"\x1f");
            }
            hasher.update(b"\x1e");
        }
        hasher
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::tbl_def;

    #[test]
    fn the_fingerprint_follows_content_and_changes_with_any_cell_or_column() {
        let a = tbl_def!((id: i64 => [1, 2]), (word: ["x", "y"])).expect("frame");
        let same = tbl_def!((id: i64 => [1, 2]), (word: ["x", "y"])).expect("frame");
        let other_value = tbl_def!((id: i64 => [1, 2]), (word: ["x", "z"])).expect("frame");
        let other_name = tbl_def!((id: i64 => [1, 2]), (term: ["x", "y"])).expect("frame");
        let other_order = tbl_def!((id: i64 => [2, 1]), (word: ["y", "x"])).expect("frame");

        assert_eq!(a.fingerprint(), same.fingerprint());
        assert_eq!(a.fingerprint().len(), 64);
        for different in [other_value, other_name, other_order] {
            assert_ne!(a.fingerprint(), different.fingerprint());
        }
    }
}
