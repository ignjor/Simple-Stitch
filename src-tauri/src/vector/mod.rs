//! Motor de vectorización y documento vectorial editable.
//!
//! Convierte el resultado procesado en memoria en un documento tipado en
//! milímetros: mapa de etiquetas exacto, segmentación categórica propia para
//! VTracer (`Cutout` + `Spline`), límites compartidos, validación topológica
//! con Clipper2, comparación raster de ida y vuelta, edición atómica con
//! historial propio y detección de documentos obsoletos.

pub mod build;
pub mod document;
pub mod edit;
pub mod error;
pub mod exact_frontend;
pub mod geometry;
pub mod label_map;
pub mod model;
pub mod raster_compare;
pub mod store;
pub mod vectorize;
