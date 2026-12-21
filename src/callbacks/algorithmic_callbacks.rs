use slint::{Model, ModelExt, ModelRc, VecModel};
use crate::compiled_ui::DisplayableFsEntryData;
use crate::utils::slint_helpers::contexts::root_context::root_context::RootContext;

pub fn sort_alphabetically(
    fs_entries: ModelRc<DisplayableFsEntryData>,
    ctx: RootContext
) -> ModelRc<DisplayableFsEntryData> {
    ModelRc::new(
        fs_entries.sort_by(
            |a, b|
                a.name.cmp(&b.name)
        )
    )
}