use crate::callbacks::file_ops_callbacks;
use slint::SharedString;
use std::path::PathBuf;
use slint::ModelRc;

use crate::compiled_ui::DisplayableFsEntryData;

use crate::callbacks::algorithmic_callbacks;

use crate::callbacks::callback_helpers::create_slint_callback;
use crate::utils::slint_helpers::contexts::root_context::root_context::RootContext;

pub fn setup_callbacks(ctx: RootContext) {
    setup_callbacks_internal(ctx);
}

// TODO: Make each callback registration one line. Note: This is already pretty good, but it could be better.
fn setup_callbacks_internal(ctx: RootContext) {
    ctx.get_callbacks().on_directory_updated(
        create_slint_callback!(|string: SharedString, ctx: RootContext| {
            file_ops_callbacks::directory_updated(
                PathBuf::from(string.to_string()),
                ctx
            );
        }, ctx.clone(), string: SharedString)
    );

    ctx.get_callbacks().on_fs_entry_clicked(
        create_slint_callback!(
            file_ops_callbacks::fs_entry_clicked,
            ctx.clone(), fs_entry: DisplayableFsEntryData
        )
    );

    ctx.get_callbacks().on_sort_alphabetically(
        create_slint_callback!(
            algorithmic_callbacks::sort_alphabetically, 
            ctx.clone(), 
            fs_entries: ModelRc<DisplayableFsEntryData>
        )
    )
}