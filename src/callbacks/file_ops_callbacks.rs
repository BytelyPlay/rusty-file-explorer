use std::iter::{once, Once};
use crate::compiled_ui::DisplayableFsEntryData;
use crate::utils::slint_helpers::app_context::AppContext;
use crate::utils::slint_helpers::open_folder_in_ui::open_folder;
use std::path::PathBuf;

pub fn fs_entry_clicked(
    entry: DisplayableFsEntryData,
    ctx: AppContext
) {
    if !entry.is_selected {
        ctx.get_files().set_vec(
            ctx.get_files()
                .iter()
                .map(|fs_entry| DisplayableFsEntryData {
                    is_selected: false,

                    icon: fs_entry.icon,
                    name: fs_entry.name
                })
                .collect()
        );
        // TODO: Properly update the entry to be selected.
        ctx.get_files().set_vec(
            ctx.get_files().iter()
                .filter(
                    |v| v.name.to_string() !=
                        entry.name.to_string()
                )
                .collect()
        );
        ctx.get_files().push(
            DisplayableFsEntryData {
                is_selected: true,

                icon: entry.icon,
                name: entry.name
            }
        );

        return;
    }
    
    let open_dir = ctx.get_open_directory();
    let joined_open_dir = open_dir.join(entry.name.clone());

    open_folder(joined_open_dir, ctx);
}
pub fn directory_updated(
    new_dir: PathBuf,
    ctx: AppContext
) {
    open_folder(new_dir, ctx);
}