macro_rules! create_slint_callback {
    (
        $callback_handler_expr:expr,
        $app_ctx:expr,
        $($arg_identifier:ident : $arg_type:ty),*
    ) => {
        {
            let callback_handler = $callback_handler_expr;

            let ctx: RootContext = $app_ctx.clone();
            let weak_ctx = ctx.as_weak();

            move |$($arg_identifier : $arg_type),*| {
                callback_handler(
                    $($arg_identifier),*,
                    weak_ctx.clone().upgrade().expect(
                        "Upgrading the WeakRootContext failed. \
                        Cannot really do much anymore to handle this. It returned an None."
                    )
                )
            }
        }
    }
}

pub(crate) use create_slint_callback;