pub mod callbacks;
pub mod compiled_ui;
pub mod utils;

use crate::callbacks::file_callback_setup::setup_callbacks;
use crate::compiled_ui::MainWindow;
use crate::utils::fill_initial_files::fill_initial_files;
use crate::utils::slint_helpers::app_context::AppContext;
use slint::ComponentHandle;
use std::rc::Rc;
use env_logger::Env;

// TODO: A lot of code in this crate needs to be moved into a separate library crate to be reused, that needs to be considered at some point in the future.

#[tokio::main]
async fn main() {
    env_logger::init_from_env(
        Env::default()
            .default_filter_or(
                "info"
            )
    );

    let main_window = MainWindow::new()
        .expect("Something went wrong creating the main window.");
    
    let app_context = AppContext::new(
        main_window.clone_strong()
    );

    setup_callbacks(app_context.as_weak());
    fill_initial_files(app_context);

    main_window
        .run()
        .expect("Something went wrong running the main window.");
}