use std::io;
use std::path::PathBuf;
use crate::utils::fs_entry_data::FsEntryData;

/// This opens a folder asynchronously using Tokio.
/// The output will be a bunch of file names that are under this directory.
pub async fn open_folder_async(folder: PathBuf) -> io::Result<Vec<FsEntryData>> {
    let mut read_dir = tokio::fs::read_dir(folder).await?;
    let mut accumulated_entries: Vec<FsEntryData> = vec![];
    
    while let Some(entry) = read_dir.next_entry().await? {
        accumulated_entries.push(
            FsEntryData {
                path: entry.path(),
                file_name: entry.file_name().into(),
            }
        );
    }
    
    Ok(accumulated_entries)
}