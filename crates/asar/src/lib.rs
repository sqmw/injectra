//! Pure-Rust ASAR reader, integrity hasher, directory packer, and archive rewriter.
mod format;
mod integrity;
mod rewrite;
mod tree;
mod unpacked;

pub use format::{
    AsarArchive, RawHeader, encode_pickle_header, extract_file, is_safe_relative, read_header,
    stat_entry, unpacked_dir,
};
pub use integrity::{DEFAULT_BLOCK_SIZE, file_integrity, sha256_hex};
pub use rewrite::{AsarRewriteMode, append_rewrite, rebuild, rewrite};
pub use unpacked::create_package;
