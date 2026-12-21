use crate::compiled_ui::{Callbacks, DisplayableFsEntryData, ErrorDialog, MainWindow, State};
use crate::utils::slint_helpers::model_rc_accessors::ModelRcAccessor;
use slint::ComponentHandle;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock, Weak};
use log::warn;
use crate::utils::slint_helpers::contexts::root_context::root_context_raw_data::RootContextRawData;
use crate::utils::slint_helpers::contexts::root_context::weak_root_context::WeakRootContext;

pub type RootContextRawDataLock = RwLock<RootContextRawData>;
pub type StrongRootContextRawData = Arc<RootContextRawDataLock>;
pub type WeakRootContextRawData = Weak<RootContextRawDataLock>;

/// This is basically just a wrapper for MainWindow, which is reference-counted.
/// It does have a reference-counted raw data.
/// 
/// So in turn, when you clone RootContext. You just create a new reference to main_window.
pub struct RootContext {
    main_window: MainWindow,
    raw_data: StrongRootContextRawData
}

impl RootContext {
    pub fn new(main_window: MainWindow) -> Self {
        Self::new_with_raw_data(
            main_window,
            Arc::new(
                RwLock::new(
                    RootContextRawData {
                        open_path: PathBuf::new()
                    }
                )
            )
        )
    }
    pub fn new_with_raw_data(
        main_window: MainWindow,
        raw_data: StrongRootContextRawData
    ) -> Self {
        RootContext {
            main_window,
            raw_data
        }
    }
}
impl RootContext {
    pub fn get_callbacks(&self) -> Callbacks {
        self.main_window.global::<Callbacks>()
    }
    pub fn get_files(&self) -> ModelRcAccessor<DisplayableFsEntryData> {
        // Stupid, but I kind of have to do this
        let cloned_self_1 = self.clone();
        let cloned_self_2 = self.clone();

        ModelRcAccessor::new(
            Box::new(
                move || cloned_self_1.main_window.global::<State>()
                    .get_files()
            ),
            Box::new(
                move |files| cloned_self_2.main_window.global::<State>()
                    .set_files(files)
            )
        )
    }
    /// This doesn't change anything other than the directory bar.
    pub fn get_open_directory(&self) -> PathBuf {
        self.raw_data
            .read()
            // TODO: Don't unwrap
            .unwrap()
            .open_path
            .clone()
    }
}
impl RootContext {
    /// This doesn't change anything other than the directory bar.
    pub fn set_open_directory(&self, path: &Path) {
        self.main_window.global::<State>()
            .set_currently_open_directory(
                path.to_string_lossy()
                    .to_string()
                    .into()
            );
        self.raw_data
            .write()
            // TODO: Don't unwrap
            .unwrap()
            .open_path = path.to_path_buf();
    }
}
impl RootContext {
    pub fn show_error_popup(&self, error_msg: String) {
        let error_dialog_result =
            ErrorDialog::new();

        // I don't know of a better way to handle this error.
        if let Err(err) = error_dialog_result {
            panic!("Error occurred in display_error_in_result(): {}", err);
        }
        let error_dialog = error_dialog_result.unwrap();
        let weak_error_dialog = error_dialog.as_weak();

        error_dialog.set_error_message(
            error_msg.into()
        );

        error_dialog.on_ok_clicked(
            move || {
                let opt_dialog = weak_error_dialog.upgrade();

                if let Some(dialog) = opt_dialog {
                    dialog.hide()
                        .expect(
                            "dialog.hide() didn't work when \
                            ok_clicked was called."
                        );
                } else {
                    warn!("ErrorDialog doesn't exist anymore when the callback ok_clicked was called.")
                }
            }
        );

        error_dialog
            .show()
            .expect(
                "Couldn't run error_dialog.show()"
            );
    }
}
impl RootContext {
    pub fn as_weak(&self) -> WeakRootContext {
        WeakRootContext::new(
            self.main_window.as_weak(),
            Arc::downgrade(&self.raw_data)
        )
    }
}
impl Clone for RootContext {
    /// This doesn't copy the main_window, it just creates a new strong reference.
    /// Same thing with the raw data.
    fn clone(&self) -> Self {
        Self {
            main_window: self.main_window.clone_strong(),
            raw_data: self.raw_data.clone()
        }
    }
}