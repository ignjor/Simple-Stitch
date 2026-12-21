//! Motor de procesamiento de imagen de Simple Stitch.
//!
//! Módulos independientes de Tauri: decodificación validada a RGBA8, ajustes
//! no destructivos sobre copias de trabajo, cuantización, generación de
//! previsualizaciones reducidas y almacenamiento en memoria de la sesión.
//! Toda la lógica de esta capa es testeable sin levantar la ventana.

pub mod adjustments;
pub mod background;
pub mod color;
pub mod color_removal;
pub mod decode;
pub mod edges;
pub mod edits;
pub mod error;
pub mod mask;
pub mod noise;
pub mod pipeline;
pub mod preview;
pub mod quantize;
pub mod session;
