use liftoff_adapters::liftoff_file::{self, LiftoffFile, ModelFile, Variant};

/// They use JX airfoils, because there is no permission yet to ship the original ones.
pub fn files() -> Vec<ModelFile> {
    [
        include_str!("../samples/quasar-e.liftoff"),
        include_str!("../samples/asw-15b.liftoff"),
        include_str!("../samples/nimbus-4.liftoff"),
    ]
    .map(start_from)
    .into()
}

/// A usual glider of 2.5 m. The file has only a few inputs, so that Liftoff suggests the rest.
pub fn new_model(name: String) -> ModelFile {
    ModelFile {
        name,
        ..start_from(include_str!("../samples/new-model.liftoff"))
    }
}

/// Copies the values of `source`, but not its description. Nobody has built the copy yet.
pub fn new_variant(name: String, source: Option<Variant>) -> Variant {
    let source = source.unwrap_or_else(|| new_model(name.clone()).variants.swap_remove(0));
    Variant {
        id: uuid::Uuid::new_v4().to_string(),
        name,
        description: None,
        spar_build: None,
        ..source
    }
}

fn start_from(content: &str) -> ModelFile {
    let Ok(LiftoffFile::Model(mut file)) = liftoff_file::read(content.as_bytes()) else {
        panic!("an embedded model is broken");
    };
    // Every model that starts from a sample is a new one.
    file.id = uuid::Uuid::new_v4().to_string();
    *file
}
