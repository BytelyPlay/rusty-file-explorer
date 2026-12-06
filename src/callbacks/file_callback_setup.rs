use std::path::PathBuf;
use std::rc::Rc;
use log::{error, warn};
use crate::callbacks::file_ops_callbacks;

use crate::compiled_ui::DisplayableFsEntryData;
use crate::utils::slint_helpers::app_context::AppContext;

pub fn setup_callbacks(weak_ctx: std::rc::Weak<AppContext>) {
    if let Some(ctx) = weak_ctx.upgrade() {
        setup_callbacks_internal(ctx.clone());
    } else {
        error!("For some reason, weak pointer to the AppContext was not able to be upgraded. \
        Cannot setup callbacks.");
    }
}

// TODO: Make each callback registration one line.
fn setup_callbacks_internal(ctx: Rc<AppContext>) {
    let weak_ctx = Rc::downgrade(&ctx);

    ctx.get_callbacks().on_fs_entry_clicked(
        move |fs_entry: DisplayableFsEntryData| {
            if let Some(app_context) = ctx_as_strong_or_log_for_callback(
                &weak_ctx
            ) {
                file_ops_callbacks::fs_entry_clicked(
                    &fs_entry, app_context.clone()
                );
            }
        }
    );
    ctx.get_callbacks().on_directory_updated(move |new_dir| {
        file_ops_callbacks::directory_updated(PathBuf::from(new_dir.to_string()), ctx.clone());
    })
}

// TODO: Move to another source file.
fn ctx_as_strong_or_log_for_callback(
    weak_ctx: &std::rc::Weak<AppContext>
) -> Option<Rc<AppContext>> {
    let opt_ctx = weak_ctx.upgrade();

    if opt_ctx.is_none() {
        warn!("Couldn't upgrade Weak<AppContext> while calling callback\
        , this could mean that the \
        callback was somehow called after the AppContext went out of scope.")
    }
    opt_ctx
}

// TODO: Move to another source file.
macro_rules! bind_slint_callback {
    ($app_ctx:expr, $callback_name:expr, $intermediate_callback_handler:expr) => {
        let intermediate_ctx_handler: impl Fn(AppContext) =>  = $intermediate_callback_handler;
        
        let ctx: AppContext = $app_ctx.clone();
        let weak_ctx = ctx.as_wrapper();
        
        ctx.get_callbacks().on_$callback_name(
            
        );
    };
}