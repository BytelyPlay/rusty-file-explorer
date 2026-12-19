use crate::utils::slint_helpers::app_context::AppContext;
use crate::utils::slint_helpers::open_folder_in_ui::open_folder;

pub fn fill_initial_files(ctx: AppContext) {
    let _ = open_folder(dirs::home_dir().unwrap(), ctx);
}