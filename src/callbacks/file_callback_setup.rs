use crate::callbacks::file_ops_callbacks;
use slint::SharedString;
use std::path::PathBuf;
use slint::ModelRc;

use crate::compiled_ui::DisplayableFsEntryData;
use crate::utils::slint_helpers::app_context::AppContext;

use crate::callbacks::algorithmic_callbacks;

// TODO: Move to another source file.
macro_rules! bind_slint_callback {
    (
        $callback_handler_expr:expr,
        $app_ctx:expr,
        $($arg_identifier:ident : $arg_type:ty),*
    ) => {
        {
            let callback_handler = $callback_handler_expr;

            let ctx: AppContext = $app_ctx.clone();
            let weak_ctx = ctx.as_weak();

            move |$($arg_identifier : $arg_type),*| {
                callback_handler(
                    $($arg_identifier),*,
                    weak_ctx.clone().upgrade().expect(
                        "Upgrading the WeakAppContext failed. \
                        Cannot really do much anymore to handle this. It returned an None."
                    )
                )
            }
        }
    }
}

pub fn setup_callbacks(ctx: AppContext) {
    setup_callbacks_internal(ctx);
}

// TODO: Make each callback registration one line.
fn setup_callbacks_internal(ctx: AppContext) {
    ctx.get_callbacks().on_directory_updated(
        bind_slint_callback!(|string: SharedString, ctx: AppContext| {
            file_ops_callbacks::directory_updated(
                PathBuf::from(string.to_string()),
                ctx
            );
        }, ctx.clone(), string: SharedString)
    );

    ctx.get_callbacks().on_fs_entry_clicked(
        bind_slint_callback!(|fs_entry: DisplayableFsEntryData, ctx: AppContext| {
            file_ops_callbacks::fs_entry_clicked(
                fs_entry, ctx
            );
        }, ctx.clone(), fs_entry: DisplayableFsEntryData)
    );

    ctx.get_callbacks().on_sort_alphabetically(
        bind_slint_callback!(
            algorithmic_callbacks::sort_alphabetically, 
            ctx.clone(), 
            fs_entries: ModelRc<DisplayableFsEntryData>
        )
    )
}