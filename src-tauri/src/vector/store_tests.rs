use super::*;
use crate::vector::exact_frontend::{FitModeChoice, VectorizationOptions};
use crate::vector::model::RasterToDesignTransform;
use crate::vector::vectorize::VectorizeInput;
use image::{Rgba, RgbaImage};

const RED: [u8; 4] = [220, 30, 30, 255];
const BLUE: [u8; 4] = [30, 60, 220, 255];
const TRANSPARENT: [u8; 4] = [0, 0, 0, 0];

fn sample_image() -> RgbaImage {
    let mut image = RgbaImage::from_pixel(20, 10, Rgba(TRANSPARENT));
    for y in 0..10 {
        for x in 0..20 {
            image.put_pixel(x, y, Rgba(if x < 10 { RED } else { BLUE }));
        }
    }
    image
}

fn sample_palette() -> [[u8; 4]; 2] {
    [RED, BLUE]
}

fn vectorize_input<'a>(
    image: &'a RgbaImage,
    palette: &'a [[u8; 4]],
    raster_revision: u64,
) -> VectorizeInput<'a> {
    VectorizeInput {
        source_id: "img-store",
        raster_revision,
        image,
        palette,
        transform: RasterToDesignTransform::new(20, 10, 20.0, 10.0, None, None, None)
            .expect("transformación válida"),
        options: VectorizationOptions {
            fit_mode: FitModeChoice::Pixel,
            simplify_px: 0.0,
            ..VectorizationOptions::default()
        },
    }
}

#[test]
fn vectorize_applies_latest_request_and_discards_stale_responses() {
    let store = VectorStore::new();
    let image = sample_image();
    let palette = sample_palette();

    let applied = store
        .vectorize(5, &vectorize_input(&image, &palette, 3))
        .expect("vectorización válida");
    assert!(applied.applied);
    assert_eq!(applied.snapshot.raster_revision, 3);
    assert!(!applied.snapshot.can_undo);
    assert_eq!(applied.snapshot.document.raster_revision, 3);
    assert_eq!(applied.snapshot.document.components.len(), 2);

    let stale = store
        .vectorize(4, &vectorize_input(&image, &palette, 3))
        .expect("respuesta obsoleta");
    assert!(!stale.applied);
    assert_eq!(stale.snapshot.document, applied.snapshot.document);

    let newer = store
        .vectorize(6, &vectorize_input(&image, &palette, 3))
        .expect("vectorización válida");
    assert!(newer.applied);
    assert!(store.snapshot("img-store").is_some());
    assert!(store.snapshot("otro-origen").is_none());
}

#[test]
fn edits_require_the_same_raster_revision_and_support_undo_redo() {
    let store = VectorStore::new();
    let image = sample_image();
    let palette = sample_palette();
    store
        .vectorize(1, &vectorize_input(&image, &palette, 3))
        .expect("vectorización válida");

    let operation = VectorEditOperation::DeleteComponent {
        component_id: "comp-0-0".to_string(),
    };

    let stale = store
        .apply_edit("img-store", operation.clone(), Some(4))
        .expect_err("revisión obsoleta");
    assert_eq!(stale.code(), "vector_stale");
    let missing_revision = store
        .apply_edit("img-store", operation.clone(), None)
        .expect_err("sin revisión vigente");
    assert_eq!(missing_revision.code(), "vector_stale");

    let edited = store
        .apply_edit("img-store", operation, Some(3))
        .expect("edición válida");
    assert!(edited.changed);
    assert!(edited.snapshot.can_undo);
    assert!(!edited.snapshot.can_redo);
    assert_eq!(edited.snapshot.document.components.len(), 1);
    assert_eq!(edited.snapshot.document.revision, 1);

    let undone = store.undo("img-store", Some(3)).expect("deshacer válido");
    assert!(undone.changed);
    assert_eq!(undone.snapshot.document.components.len(), 2);
    assert!(undone.snapshot.can_redo);

    let nothing_to_undo = store.undo("img-store", Some(3)).expect("sin cambios");
    assert!(!nothing_to_undo.changed);
    assert_eq!(nothing_to_undo.snapshot.document.components.len(), 2);

    let redone = store.redo("img-store", Some(3)).expect("rehacer válido");
    assert!(redone.changed);
    assert_eq!(redone.snapshot.document.components.len(), 1);

    let stale_undo = store
        .undo("img-store", Some(5))
        .expect_err("revisión obsoleta");
    assert_eq!(stale_undo.code(), "vector_stale");
}

#[test]
fn release_removes_the_vector_document() {
    let store = VectorStore::new();
    let image = sample_image();
    let palette = sample_palette();
    store
        .vectorize(1, &vectorize_input(&image, &palette, 3))
        .expect("vectorización válida");
    store.remove("img-store");
    assert!(store.snapshot("img-store").is_none());
    let error = store
        .apply_edit(
            "img-store",
            VectorEditOperation::DeleteComponent {
                component_id: "comp-0-0".to_string(),
            },
            Some(3),
        )
        .expect_err("documento inexistente");
    assert_eq!(error.code(), "vector_document_not_found");
}
