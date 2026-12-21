use std::path::PathBuf;

/// This is basically just the data for the RootContext, that is Send and Sync.
/// For example: strings or integers.
pub struct RootContextRawData {
    pub open_path: PathBuf
}