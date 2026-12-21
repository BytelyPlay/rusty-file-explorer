use crate::compiled_ui::MainWindow;
use slint::{EventLoopError, Weak};
use crate::utils::slint_helpers::contexts::root_context::root_context::{RootContext, WeakRootContextRawData};

/// This is basically just RootContext, but with the Send trait.
/// Just made for the upgrade_on_slint_event_loop function.
pub struct WeakRootContext {
    weak_main_window: Weak<MainWindow>,
    raw_data: WeakRootContextRawData
}

impl WeakRootContext {
    // This tries to upgrade the WeakRootContext
    pub fn upgrade(&self) -> Option<RootContext> {
        let opt_raw_data = self.raw_data.upgrade();

        if opt_raw_data.is_none() {
            return None
        };

        self.weak_main_window.upgrade()
            .map(|main_window| {
                RootContext::new_with_raw_data(main_window, opt_raw_data.unwrap())
            })
    }
    pub fn upgrade_on_slint_event_loop(
        self,
        f: impl FnOnce(RootContext) + Send + 'static
    ) -> Result<(), EventLoopError> {
        self.weak_main_window.upgrade_in_event_loop(move |main_window| {
            let opt_raw_data = self.raw_data.upgrade();

            if let None = opt_raw_data {
                // TODO: Handle this
                todo!()
            }

            f(
                RootContext::new_with_raw_data(
                    main_window,
                    opt_raw_data.unwrap()
                )
            )
        })
    }
    pub fn new(
        weak_main_window: Weak<MainWindow>,
        raw_data: WeakRootContextRawData
    ) -> Self {
        WeakRootContext {
            weak_main_window,
            raw_data,
        }
    }
}

impl Clone for WeakRootContext {
    fn clone(&self) -> Self {
        Self::new(
            self.weak_main_window.clone(),
            self.raw_data.clone()
        )
    }
}