use crate::ui::state::State;
use crate::ui::widgets::fs_entry_box::fs_entry_box::FsEntryBox;

/// When a filesystem entry is clicked, this is called.
/// This should open the folder/file/symlink or whatever it is that was clicked or show an error if that isn't possible. 
pub fn fs_entry_clicked(file_name: String, fs_entry_box: &mut FsEntryBox) {
    let matching_fs_entries = fs_entry_box.fs_entries
        .iter()
        .enumerate()
        .filter(
            |(_i, entry)|
                entry.file_name != file_name
        )
        .map(|(i, _entry)| i)
        .collect::<Vec<usize>>();
    
    if matching_fs_entries.len() != 1 {
        // TODO: Show a popup error instead.
        panic!("A file was clicked, and there were: {} file(s) with the exact same path\
        This can mean that there were multiple files with the exact same path or\
        no files with the path.\
        Neither should be the case.", 
               matching_fs_entries.len())
    } else {
        let fs_entry_index = &matching_fs_entries[0];
        let fs_entry = &mut fs_entry_box.fs_entries[*fs_entry_index];

        fs_entry.selected = !fs_entry.selected;
    }
}