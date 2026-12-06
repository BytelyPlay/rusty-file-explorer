use crate::compiled_ui::DisplayableFsEntryData;
use crate::utils::slint_helpers::app_context::AppContext;
use crate::utils::slint_helpers::open_folder_in_ui::open_folder;
use std::path::PathBuf;
use std::rc::Rc;

pub fn fs_entry_clicked(
    entry: &DisplayableFsEntryData,
    ctx: Rc<AppContext>
) {
    let open_dir = ctx.get_open_directory();
    let joined_open_dir = open_dir.join(entry.name.clone());

    open_folder(joined_open_dir, ctx);
}
pub fn directory_updated(
    new_dir: PathBuf,
    ctx: Rc<AppContext>
) {
    ctx.set_open_directory(new_dir.as_path());
}