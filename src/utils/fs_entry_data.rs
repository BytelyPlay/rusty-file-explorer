use std::path::PathBuf;

#[derive(Clone)]
pub struct FsEntryData {
    /// This is the path.
    /// For example: /home/user/file.txt
    /// It can also be ./user/file.txt or ./file.txt though.
    pub path: PathBuf,
    
    /// This is the file name.
    /// For example: "file.txt"
    pub file_name: PathBuf
}