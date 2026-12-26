use liftoff_adapters::liftoff_file::{self, LiftoffFile, ModelFile};

/// They use JX airfoils, because there is no permission yet to ship the original ones.
pub fn files() -> Vec<ModelFile> {
    [
        include_str!("../samples/quasar-e.liftoff"),
        include_str!("../samples/asw-15b.liftoff"),
        include_str!("../samples/nimbus-4.liftoff"),
    ]
    .into_iter()
    .map(|content| match liftoff_file::read(content.as_bytes()) {
        Ok(LiftoffFile::Model(file)) => ModelFile {
            // Every model that starts from a sample is a new one.
            id: uuid::Uuid::new_v4().to_string(),
            ..*file
        },
        other => panic!("embedded sample model is broken: {other:?}"),
    })
    .collect()
}
