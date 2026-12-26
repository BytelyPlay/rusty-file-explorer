use std::path::PathBuf;

/// This is basically just the data for the RootContext, that is Send and Sync.
/// For example: strings or integers.
/// The structs lifetime must be 'static.
pub struct RootContextRawData {
    pub open_path: PathBuf
}