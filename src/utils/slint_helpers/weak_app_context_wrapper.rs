use crate::compiled_ui::MainWindow;
use crate::utils::slint_helpers::app_context::WeakAppContextRawData;
use crate::utils::slint_helpers::app_context::AppContext;
use slint::{EventLoopError, Weak};

/// This is basically just AppContext, but with the Send trait.
/// Just made for the upgrade_on_slint_event_loop function.
pub struct WeakAppContext {
    weak_main_window: Weak<MainWindow>,
    raw_data: WeakAppContextRawData
}

impl WeakAppContext {
    // This tries to upgrade the WeakAppContext
    pub fn upgrade(&self) -> Option<AppContext> {
        let opt_raw_data = self.raw_data.upgrade();

        if opt_raw_data.is_none() {
            return None
        };

        self.weak_main_window.upgrade()
            .map(|main_window| {
                AppContext::new_with_raw_data(main_window, opt_raw_data.unwrap())
            })
    }
    pub fn upgrade_on_slint_event_loop(
        self,
        f: impl FnOnce(AppContext) + Send + 'static
    ) -> Result<(), EventLoopError> {
        self.weak_main_window.upgrade_in_event_loop(move |main_window| {
            let opt_raw_data = self.raw_data.upgrade();

            if let None = opt_raw_data {
                // TODO: Handle this
                todo!()
            }

            f(
                AppContext::new_with_raw_data(
                    main_window,
                    opt_raw_data.unwrap()
                )
            )
        })
    }
    pub fn new(
        weak_main_window: Weak<MainWindow>,
        raw_data: WeakAppContextRawData
    ) -> Self {
        WeakAppContext {
            weak_main_window,
            raw_data,
        }
    }
}

impl Clone for WeakAppContext {
    fn clone(&self) -> Self {
        Self::new(
            self.weak_main_window.clone(),
            self.raw_data.clone()
        )
    }
}