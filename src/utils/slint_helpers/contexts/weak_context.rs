use std::marker::PhantomData;
use crate::utils::slint_helpers::contexts::context::Context;
use slint::{EventLoopError, StrongHandle};
use std::sync;

/// This is just a weak context.
/// Mainly made for the upgrade_on_slint_event_loop function.
pub struct WeakContext
<
    RawData: Send + Sync + 'static,
    StrongContext: Context<RawData, SlintCompOrType> + Send,
    SlintCompOrType: StrongHandle + Send + 'static
> {
    weak_main_window: slint::Weak<SlintCompOrType>,
    raw_data: sync::Weak<RawData>,

    // TODO: Make sure this is actually needed.
    _mark_strong_context_as_used: PhantomData<fn() -> StrongContext>
}

impl
<
    RawData: Send + Sync,
    StrongContext: Context<RawData, SlintCompOrType> + Send + Sync,
    SlintCompOrType: StrongHandle + Send + Sync + 'static
>
WeakContext
<
    RawData,
    StrongContext,
    SlintCompOrType
> {
    // This tries to upgrade the WeakRootContext
    pub fn upgrade(&self) -> Option<StrongContext> {
        let opt_raw_data = self.raw_data.upgrade();

        if opt_raw_data.is_none() {
            return None
        };

        self.weak_main_window.upgrade()
            .map(|main_window| {
                StrongContext::new_with_raw_data(main_window, opt_raw_data.unwrap())
            })
    }
    pub fn upgrade_on_slint_event_loop(
        self,
        f: impl FnOnce(StrongContext) + Send + 'static
    ) -> Result<(), EventLoopError> {
        let opt_raw_data = self.raw_data.upgrade();

        if let None = opt_raw_data {
            // TODO: Handle this
            todo!()
        }

        self.weak_main_window.upgrade_in_event_loop(move |main_window| {
            f(
                StrongContext::new_with_raw_data(
                    main_window,
                    opt_raw_data.unwrap()
                )
            )
        })
    }
    pub fn new(
        weak_main_window: slint::Weak<SlintCompOrType>,
        raw_data: sync::Weak<RawData>
    ) -> Self {
        Self {
            weak_main_window,
            raw_data,
            _mark_strong_context_as_used: PhantomData::default()
        }
    }
}

impl
<
    // TODO: Don't repeat the type bounds for each impl type block.

    RawData: Send + Sync,
    StrongContext: Context<RawData, SlintCompOrType> + Send + Sync,
    SlintCompOrType: StrongHandle + Send + Sync + 'static
>
Clone for WeakContext
<
    RawData,
    StrongContext,
    SlintCompOrType
> {
    fn clone(&self) -> Self {
        Self::new(
            self.weak_main_window.clone(),
            self.raw_data.clone()
        )
    }
}