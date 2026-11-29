//! Source identity and immutable byte provenance.
//!
//! A Source pins content by hash and records its URI, media type, and byte
//! length. Corpus holds references to the bytes through this object.

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ContentHash(pub String);

impl ContentHash {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// MIME / structure declaration carried by a `Source`. Free-form for now;
/// future passes may constrain to a registered enum.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MediaType(pub String);

impl MediaType {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A single `Source` row: the immutable, content-addressed evidentiary
/// substrate for a `Document`. Carries no schema and no bytes — only the
/// addressing tuple `(uri, hash, media_type, len)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub uri: String,
    pub hash: ContentHash,
    pub media_type: MediaType,
    pub len: u64,
}

impl Source {
    pub fn new(
        uri: impl Into<String>,
        hash: impl Into<String>,
        media_type: impl Into<String>,
        len: u64,
    ) -> Self {
        Self {
            uri: uri.into(),
            hash: ContentHash(hash.into()),
            media_type: MediaType(media_type.into()),
            len,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_hash_and_media_type_are_thin_newtypes() {
        let h = ContentHash("sha256:zzz".into());
        let m = MediaType("application/json".into());
        assert_eq!(h.as_str(), "sha256:zzz");
        assert_eq!(m.as_str(), "application/json");
    }
}
