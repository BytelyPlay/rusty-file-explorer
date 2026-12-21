use crate::utils::slint_helpers::contexts::root_context::root_context::RootContext;
use crate::utils::slint_helpers::open_folder_in_ui::open_folder;

pub fn fill_initial_files(ctx: RootContext) {
    let _ = open_folder(dirs::home_dir().unwrap(), ctx);
}