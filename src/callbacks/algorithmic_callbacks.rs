use slint::{Model, ModelExt, ModelRc, VecModel};
use crate::compiled_ui::DisplayableFsEntryData;
use crate::utils::slint_helpers::app_context::AppContext;

pub fn sort_alphabetically(
    fs_entries: ModelRc<DisplayableFsEntryData>,
    ctx: AppContext
) -> ModelRc<DisplayableFsEntryData> {
    ModelRc::new(
        fs_entries.sort_by(
            |a, b|
                a.name.cmp(&b.name)
        )
    )
}