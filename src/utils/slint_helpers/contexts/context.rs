use std::sync::Arc;

pub trait Context<RawData, SlintCompOrType> {
    fn new(
        slint_comp_or_type: SlintCompOrType
    ) -> Self;
    fn new_with_raw_data(
        slint_comp_or_type: SlintCompOrType,
        raw_data: Arc<RawData>
    ) -> Self;
}