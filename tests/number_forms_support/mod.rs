use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

// Generated forms inherit the documentation and coverage of their plain functions.
pub(crate) fn names() -> BTreeSet<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated");
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|entry| fs::read_to_string(entry.ok()?.path()).ok())
        .flat_map(|text| {
            text.lines()
                .filter_map(|line| line.strip_prefix("pub fn "))
                .filter_map(|rest| rest.split_once('(').map(|(name, _)| name.to_owned()))
                .collect::<Vec<_>>()
        })
        .collect()
}
