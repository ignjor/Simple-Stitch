use super::*;
use crate::image_processing::mask::EDIT_RESTORE;
use crate::image_processing::pipeline::process_from_base;

fn sample_image() -> RgbaImage {
    RgbaImage::from_pixel(2, 2, image::Rgba([10, 20, 30, 255]))
}

#[test]
fn ignores_stale_preview_updates() {
    let store = ImageStore::new();
    let source_id = store.create(sample_image(), vec![1, 2, 3]);

    let newer = store
        .apply_result(&source_id, 5, vec![9], None)
        .expect("origen existe");
    assert!(newer.applied);
    assert_eq!(newer.revision, 1);

    let stale = store
        .apply_result(&source_id, 4, vec![0], None)
        .expect("origen existe");
    assert!(!stale.applied);
    assert_eq!(stale.revision, 1);

    let preview = store
        .preview(&source_id, PreviewVariant::Result)
        .expect("preview existe");
    assert_eq!(*preview, vec![9]);
}

#[test]
fn original_preview_stays_immutable_after_result_updates() {
    let store = ImageStore::new();
    let source_id = store.create(sample_image(), vec![1, 2, 3]);
    let _ = store.apply_result(&source_id, 1, vec![7, 7], None);
    let original_preview = store
        .preview(&source_id, PreviewVariant::Original)
        .expect("preview original");
    assert_eq!(*original_preview, vec![1, 2, 3]);
}

#[test]
fn remove_releases_the_source() {
    let store = ImageStore::new();
    let source_id = store.create(sample_image(), vec![1]);
    store.remove(&source_id);
    assert!(store.original(&source_id).is_none());
}

fn region_image() -> RgbaImage {
    let mut image = RgbaImage::from_pixel(7, 7, image::Rgba([255, 255, 255, 255]));
    for y in 2..5 {
        for x in 2..5 {
            image.put_pixel(x, y, image::Rgba([20, 20, 20, 255]));
        }
        image.put_pixel(3, 3, image::Rgba([255, 255, 255, 255]));
    }
    image
}

#[test]
fn region_selection_and_strokes_are_undoable_without_touching_original() {
    let store = ImageStore::new();
    let original = region_image();
    let snapshot = original.clone();
    let source_id = store.create(original, vec![1]);

    let selected = store
        .select_region(
            &source_id,
            3.5 / 7.0,
            3.5 / 7.0,
            &ImageProcessingSettings::default(),
        )
        .expect("consulta válida")
        .expect("origen existe");
    assert_eq!(selected.changed_pixels, 1);
    assert!(selected.can_undo);
    assert!(!selected.can_redo);

    let mask = store.snapshot(&source_id).expect("origen existe").1;
    assert_eq!(mask.state_at(3, 3), EDIT_ERASE);
    assert_eq!(
        *store.original(&source_id).expect("origen existe"),
        snapshot
    );

    let stroke = store
        .apply_stroke(
            &source_id,
            StrokeTool::Restore,
            1,
            &[(3.5 / 7.0, 3.5 / 7.0)],
        )
        .expect("trazo válido")
        .expect("origen existe");
    assert_eq!(stroke.changed_pixels, 1);
    assert!(store.undo(&source_id).expect("origen existe").can_redo);

    let mask_after_undo = store.snapshot(&source_id).expect("origen existe").1;
    assert_eq!(mask_after_undo.state_at(3, 3), EDIT_ERASE);

    let after_second_undo = store.undo(&source_id).expect("origen existe");
    assert!(!after_second_undo.can_undo);
    assert!(after_second_undo.can_redo);
    let mask_after_second_undo = store.snapshot(&source_id).expect("origen existe").1;
    assert_eq!(mask_after_second_undo.state_at(3, 3), 0);

    let redone = store.redo(&source_id).expect("origen existe");
    assert_eq!(redone.changed_pixels, 1);
    assert!(redone.can_undo);
    let mask_after_redo = store.snapshot(&source_id).expect("origen existe").1;
    assert_eq!(mask_after_redo.state_at(3, 3), EDIT_ERASE);
}

#[test]
fn selecting_an_already_transparent_exterior_does_not_add_history() {
    let store = ImageStore::new();
    let source_id = store.create(region_image(), vec![1]);
    let mut settings = ImageProcessingSettings::default();
    settings.background.enabled = true;
    settings.background.sample_color = Some(crate::image_processing::pipeline::SampleColor {
        r: 255,
        g: 255,
        b: 255,
    });
    settings.background.tolerance = 0;

    let outcome = store
        .select_region(&source_id, 0.5 / 7.0, 0.5 / 7.0, &settings)
        .expect("consulta válida")
        .expect("origen existe");
    assert_eq!(outcome.changed_pixels, 0);
    assert!(!outcome.can_undo);
    assert!(!outcome.can_redo);
}

#[test]
fn editing_a_missing_source_reports_none() {
    let store = ImageStore::new();
    assert!(
        store
            .select_region("missing", 0.5, 0.5, &ImageProcessingSettings::default())
            .unwrap()
            .is_none()
    );
    assert!(
        store
            .apply_stroke("missing", StrokeTool::Erase, 4, &[(0.5, 0.5)])
            .unwrap()
            .is_none()
    );
    assert!(store.undo("missing").is_none());
    assert!(store.redo("missing").is_none());
}

fn color_logo() -> RgbaImage {
    let mut image = RgbaImage::from_pixel(10, 8, image::Rgba([150, 150, 150, 255]));
    for y in 0..4 {
        for x in 5..10 {
            image.put_pixel(x, y, image::Rgba([20, 20, 20, 255]));
        }
    }
    for y in 4..8 {
        for x in 5..10 {
            image.put_pixel(x, y, image::Rgba([200, 40, 40, 255]));
        }
    }
    image
}

fn quantized_settings() -> ImageProcessingSettings {
    let mut settings = ImageProcessingSettings::default();
    settings.color_reduction.enabled = true;
    settings.color_reduction.max_colors = 3;
    settings.color_reduction.dithering = false;
    settings
}

fn top_half_polygon() -> Vec<(f32, f32)> {
    vec![(0.0, 0.0), (1.0, 0.0), (1.0, 0.5), (0.0, 0.5)]
}

#[test]
fn local_color_deletion_preserves_same_color_outside_and_updates_history() {
    let store = ImageStore::new();
    let original = color_logo();
    let snapshot_original = original.clone();
    let source_id = store.create(original, vec![1]);
    let settings = quantized_settings();

    let base_snapshot = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .expect("origen existe");
    let target = base_snapshot.base.image.get_pixel(0, 0);
    let target_rgba = [target[0], target[1], target[2], target[3]];
    assert_eq!(
        *base_snapshot.base.image.get_pixel(0, 6),
        *target,
        "el mismo color debe aparecer fuera del lazo"
    );
    let total_target_count = base_snapshot
        .base
        .image
        .pixels()
        .filter(|pixel| [pixel[0], pixel[1], pixel[2], pixel[3]] == target_rgba)
        .count();
    let top_target_count = base_snapshot
        .base
        .image
        .pixels()
        .take(10 * 4)
        .filter(|pixel| [pixel[0], pixel[1], pixel[2], pixel[3]] == target_rgba)
        .count();
    assert!(top_target_count > 0);
    assert!(total_target_count > top_target_count);

    let outcome = store
        .delete_colors_in_selection(&source_id, &top_half_polygon(), &[target_rgba], &settings)
        .unwrap()
        .expect("origen existe");
    assert_eq!(outcome.changed_pixels as usize, top_target_count);
    assert!(outcome.can_undo);
    assert!(!outcome.can_redo);

    let after = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .expect("origen existe");
    assert_eq!(after.color_operations.len(), 1);
    let processed = process_from_base(&after.base, &settings, &after.color_operations).unwrap();
    assert_eq!(processed.image.get_pixel(0, 0)[3], 0);
    assert_eq!(processed.image.get_pixel(0, 6)[3], 255);
    assert_eq!(
        processed
            .palette
            .iter()
            .find(|entry| entry.rgba == target_rgba)
            .map(|entry| entry.pixel_count),
        Some((total_target_count - top_target_count) as u32)
    );
    assert_eq!(*store.original(&source_id).unwrap(), snapshot_original);

    // Un color que no existe dentro del lazo no añade historial.
    let absent = base_snapshot.base.image.get_pixel(9, 7);
    let absent_rgba = [absent[0], absent[1], absent[2], absent[3]];
    let no_match = store
        .delete_colors_in_selection(&source_id, &top_half_polygon(), &[absent_rgba], &settings)
        .unwrap()
        .expect("origen existe");
    assert_eq!(no_match.changed_pixels, 0);
    let after_no_match = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .expect("origen existe");
    assert_eq!(after_no_match.color_operations.len(), 1);

    // Deshacer restaura los píxeles del lazo y rehacer los vuelve a eliminar.
    let undone = store.undo(&source_id).expect("origen existe");
    assert_eq!(undone.changed_pixels, 0);
    assert!(!undone.can_undo);
    assert!(undone.can_redo);
    let after_undo = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .expect("origen existe");
    assert!(after_undo.color_operations.is_empty());
    let restored =
        process_from_base(&after_undo.base, &settings, &after_undo.color_operations).unwrap();
    assert_eq!(restored.image, after_undo.base.image);

    let redone = store.redo(&source_id).expect("origen existe");
    assert!(redone.can_undo);
    assert!(!redone.can_redo);
    let after_redo = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .expect("origen existe");
    assert_eq!(after_redo.color_operations.len(), 1);
    let removed_again =
        process_from_base(&after_redo.base, &settings, &after_redo.color_operations).unwrap();
    assert_eq!(removed_again.image.get_pixel(0, 0)[3], 0);
}

#[test]
fn base_cache_is_reused_for_color_deletions_and_invalidated_by_mask_edits() {
    let store = ImageStore::new();
    let source_id = store.create(color_logo(), vec![1]);
    let settings = quantized_settings();

    let first = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .unwrap();
    let second = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .unwrap();
    assert!(Arc::ptr_eq(&first.base, &second.base));

    store
        .apply_stroke(&source_id, StrokeTool::Erase, 2, &[(0.05, 0.05)])
        .unwrap();
    let after_stroke = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .unwrap();
    assert!(!Arc::ptr_eq(&first.base, &after_stroke.base));

    let target = after_stroke.base.image.get_pixel(9, 1);
    let target_rgba = [target[0], target[1], target[2], target[3]];
    let deleted = store
        .delete_colors_in_selection(&source_id, &top_half_polygon(), &[target_rgba], &settings)
        .unwrap()
        .unwrap();
    assert!(deleted.changed_pixels > 0);
    let after_color = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .unwrap();
    assert!(Arc::ptr_eq(&after_stroke.base, &after_color.base));
}

#[test]
fn color_deletion_undo_redo_keeps_chronology_with_mask_strokes() {
    let store = ImageStore::new();
    let source_id = store.create(color_logo(), vec![1]);
    let settings = quantized_settings();

    store
        .apply_stroke(&source_id, StrokeTool::Erase, 2, &[(0.05, 0.05)])
        .unwrap();
    let base = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .unwrap();
    let target = base.base.image.get_pixel(9, 1);
    let target_rgba = [target[0], target[1], target[2], target[3]];
    let deleted = store
        .delete_colors_in_selection(&source_id, &top_half_polygon(), &[target_rgba], &settings)
        .unwrap()
        .unwrap();
    assert!(deleted.changed_pixels > 0);

    let undo_color = store.undo(&source_id).unwrap();
    assert!(undo_color.can_undo);
    assert!(undo_color.can_redo);
    let mask_after_undo_color = store.snapshot(&source_id).unwrap().1;
    assert_eq!(mask_after_undo_color.state_at(0, 0), EDIT_ERASE);
    let snapshot = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .unwrap();
    assert!(snapshot.color_operations.is_empty());

    let undo_stroke = store.undo(&source_id).unwrap();
    assert!(!undo_stroke.can_undo);
    assert_eq!(undo_stroke.changed_pixels, 1);
    let mask_restored = store.snapshot(&source_id).unwrap().1;
    assert_eq!(mask_restored.state_at(0, 0), 0);

    store.redo(&source_id).unwrap();
    assert_eq!(
        store.snapshot(&source_id).unwrap().1.state_at(0, 0),
        EDIT_ERASE
    );
    store.redo(&source_id).unwrap();
    let final_snapshot = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .unwrap();
    assert_eq!(final_snapshot.color_operations.len(), 1);
    match &final_snapshot.color_operations[0] {
        ColorOperation::Deletion(deletion) => {
            assert!(deletion.colors.contains(&target_rgba));
        }
        other => panic!("se esperaba una eliminación de color, se obtuvo {other:?}"),
    }
}

#[test]
fn color_deletion_requires_active_color_reduction() {
    let store = ImageStore::new();
    let source_id = store.create(color_logo(), vec![1]);
    let error = store
        .delete_colors_in_selection(
            &source_id,
            &top_half_polygon(),
            &[[150, 150, 150, 255]],
            &ImageProcessingSettings::default(),
        )
        .unwrap_err();
    assert_eq!(error.code(), "invalid_edit");
}

fn base_colors(
    store: &ImageStore,
    source_id: &str,
    settings: &ImageProcessingSettings,
) -> (Arc<QuantizedBase>, [u8; 4], [u8; 4], [u8; 4]) {
    let snapshot = store
        .process_snapshot(source_id, settings)
        .unwrap()
        .expect("origen existe");
    let pixel_rgba = |x: u32, y: u32| {
        let pixel = snapshot.base.image.get_pixel(x, y);
        [pixel[0], pixel[1], pixel[2], pixel[3]]
    };
    let gray = pixel_rgba(0, 0);
    let black = pixel_rgba(9, 1);
    let red = pixel_rgba(9, 6);
    assert_ne!(gray, black);
    assert_ne!(black, red);
    assert_ne!(gray, red);
    (snapshot.base, gray, black, red)
}

fn count_color_in_rows(image: &RgbaImage, rows: std::ops::Range<u32>, rgba: [u8; 4]) -> u32 {
    image
        .pixels()
        .enumerate()
        .filter(|(index, pixel)| {
            let y = (*index as u32) / image.width();
            rows.contains(&y) && [pixel[0], pixel[1], pixel[2], pixel[3]] == rgba
        })
        .count() as u32
}

fn palette_count(
    processed: &crate::image_processing::pipeline::ProcessedImage,
    rgba: [u8; 4],
) -> Option<u32> {
    processed
        .palette
        .iter()
        .find(|entry| entry.rgba == rgba)
        .map(|entry| entry.pixel_count)
}

#[test]
fn multiple_colors_are_deleted_as_one_reversible_history_step() {
    let store = ImageStore::new();
    let source_id = store.create(color_logo(), vec![1]);
    let settings = quantized_settings();
    let (base_image, gray, black, red) = base_colors(&store, &source_id, &settings);
    let base_snapshot = base_image.image.clone();
    let top_gray = count_color_in_rows(&base_image.image, 0..4, gray);
    let top_black = count_color_in_rows(&base_image.image, 0..4, black);
    let outside_gray = count_color_in_rows(&base_image.image, 4..8, gray);
    let outside_red = count_color_in_rows(&base_image.image, 4..8, red);
    assert!(top_gray > 0 && top_black > 0 && outside_gray > 0 && outside_red > 0);

    let outcome = store
        .delete_colors_in_selection(&source_id, &top_half_polygon(), &[gray, black], &settings)
        .unwrap()
        .expect("origen existe");
    assert_eq!(outcome.changed_pixels, top_gray + top_black);
    assert!(outcome.can_undo);
    assert!(!outcome.can_redo);

    let after = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .expect("origen existe");
    assert_eq!(
        after.color_operations.len(),
        1,
        "una sola operación atómica"
    );
    let processed = process_from_base(&after.base, &settings, &after.color_operations).unwrap();
    assert_eq!(processed.image.get_pixel(0, 0)[3], 0);
    assert_eq!(processed.image.get_pixel(9, 1)[3], 0);
    assert_eq!(*processed.image.get_pixel(0, 6), image::Rgba(gray));
    assert_eq!(*processed.image.get_pixel(9, 6), image::Rgba(red));
    assert_eq!(count_color_in_rows(&processed.image, 0..4, gray), 0);
    assert_eq!(count_color_in_rows(&processed.image, 0..4, black), 0);
    assert_eq!(palette_count(&processed, gray), Some(outside_gray));
    assert_eq!(palette_count(&processed, black), None);
    assert_eq!(palette_count(&processed, red), Some(outside_red));
    assert_eq!(*store.original(&source_id).unwrap(), color_logo());

    // Un único deshacer restaura todos los píxeles afectados.
    let undone = store.undo(&source_id).expect("origen existe");
    assert!(!undone.can_undo);
    assert!(undone.can_redo);
    let after_undo = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .expect("origen existe");
    assert!(after_undo.color_operations.is_empty());
    let restored =
        process_from_base(&after_undo.base, &settings, &after_undo.color_operations).unwrap();
    assert_eq!(restored.image, base_snapshot);
    assert_eq!(
        palette_count(&restored, gray),
        Some(top_gray + outside_gray)
    );
    assert_eq!(palette_count(&restored, black), Some(top_black));

    // Un único rehacer vuelve a aplicar la eliminación de ambos colores.
    let redone = store.redo(&source_id).expect("origen existe");
    assert!(redone.can_undo);
    assert!(!redone.can_redo);
    let after_redo = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .expect("origen existe");
    assert_eq!(after_redo.color_operations.len(), 1);
    let processed_again =
        process_from_base(&after_redo.base, &settings, &after_redo.color_operations).unwrap();
    assert_eq!(processed_again.image, processed.image);
}

#[test]
fn deletion_without_matches_in_selection_does_not_touch_history() {
    let store = ImageStore::new();
    let source_id = store.create(color_logo(), vec![1]);
    let settings = quantized_settings();
    let (base, _gray, _black, red) = base_colors(&store, &source_id, &settings);
    assert_eq!(count_color_in_rows(&base.image, 0..4, red), 0);

    let outcome = store
        .delete_colors_in_selection(&source_id, &top_half_polygon(), &[red], &settings)
        .unwrap()
        .expect("origen existe");
    assert_eq!(outcome.changed_pixels, 0);
    assert!(!outcome.can_undo);
    let after = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .expect("origen existe");
    assert!(after.color_operations.is_empty());
}

#[test]
fn color_merge_converts_exact_source_to_target_inside_polygon_and_updates_palette() {
    let store = ImageStore::new();
    let source_id = store.create(color_logo(), vec![1]);
    let settings = quantized_settings();
    let (base, gray, black, red) = base_colors(&store, &source_id, &settings);
    let top_gray = count_color_in_rows(&base.image, 0..4, gray);
    let top_black = count_color_in_rows(&base.image, 0..4, black);
    let outside_gray = count_color_in_rows(&base.image, 4..8, gray);
    let outside_red = count_color_in_rows(&base.image, 4..8, red);
    assert!(top_gray > 0 && top_black > 0 && outside_gray > 0 && outside_red > 0);

    let outcome = store
        .merge_colors_in_selection(&source_id, &top_half_polygon(), gray, black, &settings)
        .unwrap()
        .expect("origen existe");
    assert_eq!(outcome.changed_pixels, top_gray);
    assert!(outcome.can_undo);

    let after = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .expect("origen existe");
    assert_eq!(after.color_operations.len(), 1);
    assert!(
        Arc::ptr_eq(&base, &after.base),
        "la unión no invalida la base"
    );
    let processed = process_from_base(&after.base, &settings, &after.color_operations).unwrap();
    for y in 0..4 {
        for x in 0..10 {
            assert_eq!(*processed.image.get_pixel(x, y), image::Rgba(black));
        }
    }
    assert_eq!(*processed.image.get_pixel(0, 6), image::Rgba(gray));
    assert_eq!(*processed.image.get_pixel(9, 6), image::Rgba(red));
    assert_eq!(palette_count(&processed, black), Some(top_black + top_gray));
    assert_eq!(palette_count(&processed, gray), Some(outside_gray));
    assert_eq!(palette_count(&processed, red), Some(outside_red));
    assert!(
        processed
            .palette
            .iter()
            .all(|entry| [gray, black, red].contains(&entry.rgba)),
        "la unión no debe introducir colores ajenos a la paleta"
    );

    // Dirección inversa dentro del mismo lazo, tras deshacer.
    store.undo(&source_id).unwrap();
    let reverse = store
        .merge_colors_in_selection(&source_id, &top_half_polygon(), black, gray, &settings)
        .unwrap()
        .expect("origen existe");
    assert_eq!(reverse.changed_pixels, top_black);
    let after_reverse = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .expect("origen existe");
    let reversed = process_from_base(
        &after_reverse.base,
        &settings,
        &after_reverse.color_operations,
    )
    .unwrap();
    assert_eq!(*reversed.image.get_pixel(9, 1), image::Rgba(gray));
    assert_eq!(*reversed.image.get_pixel(0, 0), image::Rgba(gray));
    assert_eq!(*reversed.image.get_pixel(9, 6), image::Rgba(red));
    assert_eq!(palette_count(&reversed, black), None);
    assert_eq!(
        palette_count(&reversed, gray),
        Some(outside_gray + top_gray + top_black)
    );
    assert_eq!(palette_count(&reversed, red), Some(outside_red));
}

#[test]
fn merge_validation_and_absence_of_matches_do_not_add_history() {
    let store = ImageStore::new();
    let source_id = store.create(color_logo(), vec![1]);
    let settings = quantized_settings();
    let (_base, gray, black, red) = base_colors(&store, &source_id, &settings);

    let same = store
        .merge_colors_in_selection(&source_id, &top_half_polygon(), gray, gray, &settings)
        .unwrap_err();
    assert_eq!(same.code(), "invalid_edit");

    let missing = store
        .merge_colors_in_selection(
            &source_id,
            &top_half_polygon(),
            [1, 2, 3, 255],
            black,
            &settings,
        )
        .unwrap()
        .expect("origen existe");
    assert_eq!(missing.changed_pixels, 0);

    let bottom_right_polygon = vec![(0.5, 0.5), (1.0, 0.5), (1.0, 1.0), (0.5, 1.0)];
    let no_match = store
        .merge_colors_in_selection(&source_id, &bottom_right_polygon, gray, black, &settings)
        .unwrap()
        .expect("origen existe");
    assert_eq!(no_match.changed_pixels, 0);
    assert!(!no_match.can_undo);

    let after = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .expect("origen existe");
    assert!(after.color_operations.is_empty());
    assert_ne!(gray, red);
}

#[test]
fn color_merge_shares_chronological_history_with_mask_and_deletion() {
    let store = ImageStore::new();
    let source_id = store.create(color_logo(), vec![1]);
    let settings = quantized_settings();
    let (_base, _gray, _black, _red) = base_colors(&store, &source_id, &settings);

    let stroke = store
        .apply_stroke(&source_id, StrokeTool::Erase, 2, &[(0.05, 0.05)])
        .unwrap()
        .expect("origen existe");
    assert!(stroke.changed_pixels > 0);
    let after_stroke = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .expect("origen existe");
    let pixel_rgba = |x: u32, y: u32| {
        let pixel = after_stroke.base.image.get_pixel(x, y);
        [pixel[0], pixel[1], pixel[2], pixel[3]]
    };
    let gray = pixel_rgba(1, 1);
    let black = pixel_rgba(9, 1);
    let red = pixel_rgba(9, 6);
    assert!(after_stroke.base.palette.contains(&gray));
    assert!(after_stroke.base.palette.contains(&black));

    let merged = store
        .merge_colors_in_selection(&source_id, &top_half_polygon(), gray, black, &settings)
        .unwrap()
        .expect("origen existe");
    assert!(merged.changed_pixels > 0);

    let after_merge = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .expect("origen existe");
    assert_eq!(after_merge.color_operations.len(), 1);
    let processed =
        process_from_base(&after_merge.base, &settings, &after_merge.color_operations).unwrap();
    assert_eq!(*processed.image.get_pixel(2, 1), image::Rgba(black));

    // Deshacer quita primero la unión y conserva el trazo de máscara.
    let undo_merge = store.undo(&source_id).unwrap();
    assert!(undo_merge.can_undo);
    assert!(undo_merge.can_redo);
    assert_eq!(
        store.snapshot(&source_id).unwrap().1.state_at(0, 0),
        EDIT_ERASE
    );
    assert!(
        store
            .process_snapshot(&source_id, &settings)
            .unwrap()
            .unwrap()
            .color_operations
            .is_empty()
    );

    // Un segundo deshacer revierte el trazo de máscara.
    let undo_stroke = store.undo(&source_id).unwrap();
    assert!(!undo_stroke.can_undo);
    assert_eq!(store.snapshot(&source_id).unwrap().1.state_at(0, 0), 0);

    // Rehacer ambos pasos vuelve a aplicar trazo y unión en orden.
    store.redo(&source_id).unwrap();
    store.redo(&source_id).unwrap();
    let final_snapshot = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .expect("origen existe");
    assert_eq!(final_snapshot.color_operations.len(), 1);
    assert_eq!(
        store.snapshot(&source_id).unwrap().1.state_at(0, 0),
        EDIT_ERASE
    );
    assert_eq!(*final_snapshot.base.image.get_pixel(9, 6), image::Rgba(red));
}

#[test]
fn color_operations_reapply_after_reprocessing_and_keep_their_registration() {
    let store = ImageStore::new();
    let source_id = store.create(color_logo(), vec![1]);
    let settings = quantized_settings();
    let (first_base, gray, black, red) = base_colors(&store, &source_id, &settings);
    let merged = store
        .merge_colors_in_selection(&source_id, &top_half_polygon(), gray, black, &settings)
        .unwrap()
        .expect("origen existe");
    assert!(merged.changed_pixels > 0);
    let first_snapshot = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .expect("origen existe");
    let first_result = process_from_base(
        &first_snapshot.base,
        &settings,
        &first_snapshot.color_operations,
    )
    .unwrap();

    // Cambiar un ajuste invalida la base y la reconstruye; la unión se reaplica.
    let mut changed_settings = settings.clone();
    changed_settings.background.tolerance = 30;
    let rebuilt_snapshot = store
        .process_snapshot(&source_id, &changed_settings)
        .unwrap()
        .expect("origen existe");
    assert!(!Arc::ptr_eq(&first_base, &rebuilt_snapshot.base));
    assert_eq!(rebuilt_snapshot.color_operations.len(), 1);
    assert_eq!(rebuilt_snapshot.base.palette, first_snapshot.base.palette);
    let second_result = process_from_base(
        &rebuilt_snapshot.base,
        &changed_settings,
        &rebuilt_snapshot.color_operations,
    )
    .unwrap();
    assert_eq!(first_result.image, second_result.image);
    assert_eq!(first_result.palette, second_result.palette);
    assert_eq!(*second_result.image.get_pixel(0, 0), image::Rgba(black));
    assert_eq!(*second_result.image.get_pixel(0, 6), image::Rgba(gray));
    assert_eq!(*second_result.image.get_pixel(9, 6), image::Rgba(red));

    // Sin cuantización la operación no se aplica, pero permanece registrada.
    let mut disabled = changed_settings.clone();
    disabled.color_reduction.enabled = false;
    let disabled_snapshot = store
        .process_snapshot(&source_id, &disabled)
        .unwrap()
        .expect("origen existe");
    assert_eq!(disabled_snapshot.color_operations.len(), 1);
    let disabled_result = process_from_base(
        &disabled_snapshot.base,
        &disabled,
        &disabled_snapshot.color_operations,
    )
    .unwrap();
    assert_eq!(disabled_result.image, disabled_snapshot.base.image);

    // Al reactivar la cuantización con los mismos colores exactos vuelve a aplicarse.
    let restored_snapshot = store
        .process_snapshot(&source_id, &changed_settings)
        .unwrap()
        .expect("origen existe");
    let restored_result = process_from_base(
        &restored_snapshot.base,
        &changed_settings,
        &restored_snapshot.color_operations,
    )
    .unwrap();
    assert_eq!(restored_result.image, first_result.image);
}

#[test]
fn multiple_color_deletion_keeps_chronology_with_erase_and_restore() {
    let store = ImageStore::new();
    let source_id = store.create(color_logo(), vec![1]);
    let settings = quantized_settings();

    let point = (2.5 / 10.0, 1.5 / 8.0);
    let erase = store
        .apply_stroke(&source_id, StrokeTool::Erase, 3, &[point])
        .unwrap()
        .expect("origen existe");
    assert!(erase.changed_pixels > 0);
    let restore = store
        .apply_stroke(&source_id, StrokeTool::Restore, 3, &[point])
        .unwrap()
        .expect("origen existe");
    assert!(restore.changed_pixels > 0);
    assert_eq!(
        store.snapshot(&source_id).unwrap().1.state_at(2, 1),
        EDIT_RESTORE
    );

    let after_strokes = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .expect("origen existe");
    let pixel_rgba = |x: u32, y: u32| {
        let pixel = after_strokes.base.image.get_pixel(x, y);
        [pixel[0], pixel[1], pixel[2], pixel[3]]
    };
    let gray = pixel_rgba(1, 1);
    let black = pixel_rgba(9, 1);
    let deletion = store
        .delete_colors_in_selection(&source_id, &top_half_polygon(), &[gray, black], &settings)
        .unwrap()
        .expect("origen existe");
    assert!(deletion.changed_pixels > 0);

    // Deshacer quita primero la eliminación múltiple y conserva la restauración.
    let undo_color = store.undo(&source_id).unwrap();
    assert!(undo_color.can_undo);
    assert_eq!(
        store.snapshot(&source_id).unwrap().1.state_at(2, 1),
        EDIT_RESTORE
    );
    assert!(
        store
            .process_snapshot(&source_id, &settings)
            .unwrap()
            .unwrap()
            .color_operations
            .is_empty()
    );

    // Deshacer la restauración deja la goma original.
    store.undo(&source_id).unwrap();
    assert_eq!(
        store.snapshot(&source_id).unwrap().1.state_at(2, 1),
        EDIT_ERASE
    );

    // Deshacer la goma deja la máscara sin correcciones.
    let undo_erase = store.undo(&source_id).unwrap();
    assert!(!undo_erase.can_undo);
    assert_eq!(store.snapshot(&source_id).unwrap().1.state_at(2, 1), 0);

    // Rehacer en orden: goma, restauración y eliminación múltiple en un paso.
    store.redo(&source_id).unwrap();
    assert_eq!(
        store.snapshot(&source_id).unwrap().1.state_at(2, 1),
        EDIT_ERASE
    );
    store.redo(&source_id).unwrap();
    assert_eq!(
        store.snapshot(&source_id).unwrap().1.state_at(2, 1),
        EDIT_RESTORE
    );
    store.redo(&source_id).unwrap();
    let final_snapshot = store
        .process_snapshot(&source_id, &settings)
        .unwrap()
        .expect("origen existe");
    assert_eq!(final_snapshot.color_operations.len(), 1);
    let processed = process_from_base(
        &final_snapshot.base,
        &settings,
        &final_snapshot.color_operations,
    )
    .unwrap();
    assert_eq!(processed.image.get_pixel(0, 0)[3], 0);
    assert_eq!(processed.image.get_pixel(9, 1)[3], 0);
}
