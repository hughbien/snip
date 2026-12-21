//! Pure application logic. The shell supplies inputs and handles I/O.

#![forbid(unsafe_code)]
#![deny(
    clippy::disallowed_macros,
    clippy::disallowed_methods,
    clippy::disallowed_types
)]

pub mod config;
pub mod name;

/// Return whether an edited draft is byte-for-byte identical to the original.
pub fn drafts_equal(original: &[u8], draft: &[u8]) -> bool {
    original == draft
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_draft_bytes() {
        assert!(drafts_equal(b"same", b"same"));
        assert!(!drafts_equal(b"original", b"changed"));
    }
}
