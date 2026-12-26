use std::sync::{Arc, RwLock};

pub trait Context<RawData, SlintCompOrType> {
    fn new(
        slint_comp_or_type: SlintCompOrType
    ) -> Self;
    fn new_with_raw_data(
        slint_comp_or_type: SlintCompOrType,
        raw_data: Arc<RwLock<RawData>>
    ) -> Self;
}