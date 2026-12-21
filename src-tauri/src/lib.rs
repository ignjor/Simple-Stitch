//! Punto de entrada de la biblioteca Tauri de Simple Stitch.
//!
//! Los comandos son adaptadores pequeños sobre el motor de imagen; la lógica
//! de procesamiento vive en `image_processing`, independiente de Tauri.

mod commands;
mod image_processing;
mod models;
pub mod vector;

use crate::image_processing::session::ImageStore;
use crate::vector::store::VectorStore;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(ImageStore::new())
        .manage(VectorStore::new())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .register_uri_scheme_protocol("stitch", commands::preview_protocol::handle_preview_request)
        .invoke_handler(tauri::generate_handler![
            commands::image_commands::inspect_image,
            commands::image_commands::process_image,
            commands::image_commands::sample_image_color,
            commands::image_commands::select_region,
            commands::image_commands::apply_edit_stroke,
            commands::image_commands::delete_colors_in_selection,
            commands::image_commands::merge_colors_in_selection,
            commands::image_commands::undo_edit,
            commands::image_commands::redo_edit,
            commands::image_commands::release_image,
            commands::vector_commands::inspect_vector_input,
            commands::vector_commands::vectorize_image,
            commands::vector_commands::get_vector_document,
            commands::vector_commands::apply_vector_edit,
            commands::vector_commands::undo_vector_edit,
            commands::vector_commands::redo_vector_edit,
            commands::vector_commands::release_vector_document
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
