/// These are messages the FsEntry widget emits.
/// These are expected to be handled by the parent.
#[derive(Clone)]
pub enum FsEntryMessage {
    /// This is called when an FsEntry widget is clicked.
    /// The String is the file_name parameter.
    FsEntryClicked(String)
}