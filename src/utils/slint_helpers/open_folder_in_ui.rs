use crate::compiled_ui::DisplayableFsEntryData;
use crate::utils::fs_entry_data::FsEntryData;
use crate::utils::slint_helpers::display_error::display_error_in_result_async;
use futures_util::FutureExt;
use slint::Image;
use std::path::PathBuf;
use tokio::fs;
use tokio::fs::DirEntry;
use tokio::io;
use crate::utils::slint_helpers::contexts::root_context::root_context::RootContext;

/// Returns the first I/O error it gets, if it gets an error, otherwise it opens the folder.
pub async fn get_entries(folder: PathBuf) -> io::Result<Vec<FsEntryData>> {
    const DEFAULT_FILE_NAME: &str = "\
    File name couldn't be converted into a normal String\
    ";

    let mut all_entries: Vec<DirEntry> = vec![];

    {
        let mut read_dir = fs::read_dir(folder).await?;

        loop {
            if let Some(entry) = read_dir.next_entry().await? {
                all_entries.push(entry);
            } else {
                break;
            }
        }
    }

    let mut fs_entries: Vec<FsEntryData> = vec![];

    for entry in all_entries {
        let os_str = entry.file_name();
        let os_str_as_str_result = os_str.to_str();

        let file_name: String;

        match os_str_as_str_result {
            Some(str) => file_name = str.to_string(),
            None => file_name = DEFAULT_FILE_NAME.to_string()
        }

        fs_entries.push(
            FsEntryData {
                is_selected: false,
                name: file_name
            }
        );
    }

    Ok(fs_entries)
}
/// This opens a folder and handles any error that may appear.
/// At the moment, it just panics, but later on it will show a popup window that shows the error.
pub fn open_folder(folder: PathBuf, ctx: RootContext) {
    let wrapper = ctx.as_weak();

    let folder_clone = folder.clone();

    let future = get_entries(folder.clone())
        .then(async move |result| {
            if let Some(data) = display_error_in_result_async(result, wrapper.clone()) {
                display_error_in_result_async(
                    wrapper.clone().upgrade_on_slint_event_loop(
                        move |ctx| {
                            ctx.set_open_directory(folder_clone.as_path());

                            fill_file_state(
                                data, ctx
                            );
                        }
                    ),
                    wrapper.clone()
                );
            }
        });
    tokio::spawn(future);
}

fn fill_file_state(data: Vec<FsEntryData>, ctx: RootContext) {
    ctx.get_files().set_vec(data.iter()
        .map(|raw| {
            DisplayableFsEntryData {
                is_selected: raw.is_selected,
                
                icon: Image::default(),
                name: raw.name.clone().into()
            }
        })
        .collect()
    )
}