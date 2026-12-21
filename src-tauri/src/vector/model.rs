//! Modelo tipado del documento vectorial.
//!
//! Es la fuente de verdad del proyecto: la geometría se guarda en milímetros
//! locales del diseño, con nodos de anclaje, límites Bézier compartidos y
//! referencias explícitas entre regiones, componentes y límites. El SVG que
//! dibuja el visor se deriva de este modelo, nunca al revés.

use serde::{Deserialize, Serialize};

use crate::vector::error::VectorError;

/// Versión del esquema del documento vectorial.
pub const VECTOR_SCHEMA_VERSION: u32 = 1;

/// Límite prudente del área física del diseño en milímetros.
const MAX_DESIGN_DIMENSION_MM: f64 = 10_000.0;

/// Punto en milímetros del diseño (eje Y hacia abajo, igual que la imagen).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PointMm {
    pub x: f64,
    pub y: f64,
}

impl PointMm {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn is_finite(&self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

/// Transformación explícita y centralizada entre píxeles de la imagen
/// procesada y milímetros locales del diseño.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RasterToDesignTransform {
    pub raster_width_px: u32,
    pub raster_height_px: u32,
    pub design_width_mm: f64,
    pub design_height_mm: f64,
    pub hoop_id: Option<String>,
    pub hoop_width_mm: Option<f64>,
    pub hoop_height_mm: Option<f64>,
    /// Esquina superior izquierda del diseño dentro del área útil del bastidor.
    pub design_offset_mm: PointMm,
    pub scale_x_mm_per_px: f64,
    pub scale_y_mm_per_px: f64,
    /// Tolerancia física de aplanado de curvas: el más estricto entre 0,05 mm
    /// y 0,25 píxeles de la imagen original proyectados a milímetros.
    pub flatten_tolerance_mm: f64,
}

impl RasterToDesignTransform {
    pub fn new(
        raster_width_px: u32,
        raster_height_px: u32,
        design_width_mm: f64,
        design_height_mm: f64,
        hoop_id: Option<String>,
        hoop_width_mm: Option<f64>,
        hoop_height_mm: Option<f64>,
    ) -> Result<Self, VectorError> {
        if raster_width_px == 0 || raster_height_px == 0 {
            return Err(VectorError::InvalidParameters(
                "la imagen procesada no tiene dimensiones válidas".to_string(),
            ));
        }
        validate_positive_mm("ancho del diseño", design_width_mm)?;
        validate_positive_mm("alto del diseño", design_height_mm)?;
        if let (Some(width), Some(height)) = (hoop_width_mm, hoop_height_mm) {
            validate_positive_mm("ancho del bastidor", width)?;
            validate_positive_mm("alto del bastidor", height)?;
        }
        let scale_x = design_width_mm / raster_width_px as f64;
        let scale_y = design_height_mm / raster_height_px as f64;
        let flatten_tolerance_mm = 0.05_f64.min(0.25 * scale_x.min(scale_y)).max(1e-5);
        let design_offset_mm = match (hoop_width_mm, hoop_height_mm) {
            (Some(width), Some(height)) => PointMm::new(
                (width - design_width_mm) / 2.0,
                (height - design_height_mm) / 2.0,
            ),
            _ => PointMm::new(0.0, 0.0),
        };
        Ok(Self {
            raster_width_px,
            raster_height_px,
            design_width_mm,
            design_height_mm,
            hoop_id,
            hoop_width_mm,
            hoop_height_mm,
            design_offset_mm,
            scale_x_mm_per_px: scale_x,
            scale_y_mm_per_px: scale_y,
            flatten_tolerance_mm,
        })
    }

    /// Píxel de la imagen procesada → milímetros locales del diseño.
    pub fn px_to_mm(&self, x_px: f64, y_px: f64) -> PointMm {
        PointMm::new(x_px * self.scale_x_mm_per_px, y_px * self.scale_y_mm_per_px)
    }

    /// Milímetros locales del diseño → píxeles de la imagen procesada.
    pub fn mm_to_px(&self, point: PointMm) -> (f64, f64) {
        (
            point.x / self.scale_x_mm_per_px,
            point.y / self.scale_y_mm_per_px,
        )
    }

    /// Comprueba que un punto esté dentro del área del diseño con margen.
    pub fn contains_mm(&self, point: PointMm, epsilon_mm: f64) -> bool {
        point.is_finite()
            && point.x >= -epsilon_mm
            && point.y >= -epsilon_mm
            && point.x <= self.design_width_mm + epsilon_mm
            && point.y <= self.design_height_mm + epsilon_mm
    }

    pub fn is_valid(&self) -> bool {
        self.raster_width_px > 0
            && self.raster_height_px > 0
            && self.design_width_mm.is_finite()
            && self.design_width_mm > 0.0
            && self.design_height_mm.is_finite()
            && self.design_height_mm > 0.0
            && self.scale_x_mm_per_px.is_finite()
            && self.scale_x_mm_per_px > 0.0
            && self.scale_y_mm_per_px.is_finite()
            && self.scale_y_mm_per_px > 0.0
            && self.flatten_tolerance_mm.is_finite()
            && self.flatten_tolerance_mm > 0.0
    }
}

fn validate_positive_mm(label: &str, value: f64) -> Result<(), VectorError> {
    if !value.is_finite() || value <= 0.0 || value > MAX_DESIGN_DIMENSION_MM {
        return Err(VectorError::InvalidParameters(format!(
            "{label} debe ser un valor positivo en milímetros"
        )));
    }
    Ok(())
}

/// Parámetros de vectorización registrados en el documento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorizationSettings {
    pub alpha_threshold: u8,
    pub fit_mode: String,
    pub simplify_px: f64,
    pub corner_threshold_deg: i32,
    pub length_threshold_px: f64,
    pub splice_threshold_deg: i32,
    /// Identidad de la configuración del motor (VTracer + frontend exacto).
    pub vector_base_version: String,
}

/// Color de la paleta que participa en el documento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorColor {
    pub id: String,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
    /// Índice del color en la paleta visible del procesamiento raster.
    pub raster_label: u32,
    pub display_order: u32,
    pub component_count: u32,
}

/// Tipo de nodo de anclaje.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NodeType {
    Corner,
    Smooth,
}

/// Punto de anclaje compartido por todos los límites que inciden en él.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorNode {
    pub id: String,
    pub x_mm: f64,
    pub y_mm: f64,
    pub node_type: NodeType,
}

impl VectorNode {
    pub fn point(&self) -> PointMm {
        PointMm::new(self.x_mm, self.y_mm)
    }
}

/// Geometría de un límite entre sus dos nodos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum BoundaryGeometry {
    /// Segmento recto entre el nodo inicial y el final.
    Line,
    /// Curva Bézier cúbica: el control `c1` queda junto al nodo inicial y `c2`
    /// junto al final.
    Cubic { c1: PointMm, c2: PointMm },
}

/// Uso de un límite por una región y un contorno concretos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoundaryUse {
    pub region_id: String,
    pub component_id: String,
    pub contour_index: u32,
    pub forward: bool,
}

/// Límite geométrico con identidad propia. Si dos regiones comparten una
/// frontera, ambas referencian el mismo límite (una en sentido inverso).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorBoundary {
    pub id: String,
    pub start_node_id: String,
    pub end_node_id: String,
    pub geometry: BoundaryGeometry,
    pub uses: Vec<BoundaryUse>,
    pub shared: bool,
}

/// Referencia orientada a un límite desde un contorno.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoundaryRef {
    pub boundary_id: String,
    pub forward: bool,
}

/// Contorno cerrado de un componente: anillo exterior o hueco.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorContour {
    pub boundary_refs: Vec<BoundaryRef>,
    pub is_hole: bool,
    pub signed_area_mm2: f64,
    pub area_mm2: f64,
}

/// Estado de validación geométrica de un componente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ComponentState {
    Valid,
    Warning,
}

/// Componente conectado independiente de una región.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorComponent {
    pub id: String,
    pub region_id: String,
    pub color_id: String,
    pub contours: Vec<VectorContour>,
    /// Componente que envuelve a este (anidamiento), si existe.
    pub parent_component_id: Option<String>,
    pub bounds_min_mm: PointMm,
    pub bounds_max_mm: PointMm,
    pub area_mm2: f64,
    pub node_count: u32,
    pub hole_count: u32,
    pub state: ComponentState,
    pub issues: Vec<String>,
}

/// Región vectorial: un color con uno o varios componentes independientes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorRegion {
    pub id: String,
    pub color_id: String,
    pub component_ids: Vec<String>,
    pub bounds_min_mm: PointMm,
    pub bounds_max_mm: PointMm,
    pub area_mm2: f64,
    pub node_count: u32,
    pub component_count: u32,
    pub hole_count: u32,
    pub warnings: Vec<String>,
}

/// Comparación de un color entre el mapa de etiquetas raster y el documento
/// vectorial reconstruido a la resolución original.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorComparison {
    pub color_id: String,
    pub raster_pixels: u32,
    pub vector_pixels: u32,
    pub matching_pixels: u32,
    pub iou: f64,
    pub coverage_difference: f64,
    pub raster_components: u32,
    pub vector_components: u32,
    pub raster_holes: u32,
    pub vector_holes: u32,
}

/// Validación de ida y vuelta frente al raster fuente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RasterValidation {
    pub total_pixels: u32,
    pub mismatched_pixels: u32,
    pub mismatch_ratio: f64,
    pub colors: Vec<ColorComparison>,
    pub checked_against_revision: u64,
}

impl Default for RasterValidation {
    fn default() -> Self {
        Self {
            total_pixels: 0,
            mismatched_pixels: 0,
            mismatch_ratio: 0.0,
            colors: Vec::new(),
            checked_against_revision: 0,
        }
    }
}

/// Estadísticas reales del documento vectorial.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorStats {
    pub color_count: u32,
    pub region_count: u32,
    pub component_count: u32,
    pub hole_count: u32,
    pub contour_count: u32,
    pub node_count: u32,
    pub boundary_count: u32,
    pub shared_boundary_count: u32,
    pub total_area_mm2: f64,
    pub design_area_mm2: f64,
    pub small_component_count: u32,
    pub topological_problem_count: u32,
    pub partial_alpha_pixels: u32,
    pub excluded_partial_alpha_pixels: u32,
    pub transparent_pixels: u32,
}

impl VectorStats {
    pub fn empty(design_area_mm2: f64) -> Self {
        Self {
            color_count: 0,
            region_count: 0,
            component_count: 0,
            hole_count: 0,
            contour_count: 0,
            node_count: 0,
            boundary_count: 0,
            shared_boundary_count: 0,
            total_area_mm2: 0.0,
            design_area_mm2,
            small_component_count: 0,
            topological_problem_count: 0,
            partial_alpha_pixels: 0,
            excluded_partial_alpha_pixels: 0,
            transparent_pixels: 0,
        }
    }
}

/// Advertencia de calidad del documento. Nunca implica una eliminación
/// automática: el usuario decide qué detalle conservar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorWarning {
    pub code: String,
    pub message: String,
    pub component_id: Option<String>,
    pub color_id: Option<String>,
}

/// Documento vectorial completo, versionable y validado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VectorDocument {
    pub id: String,
    pub schema_version: u32,
    pub source_id: String,
    /// Revisión del resultado raster procesado usada como entrada.
    pub raster_revision: u64,
    pub settings: VectorizationSettings,
    pub transform: RasterToDesignTransform,
    pub palette: Vec<VectorColor>,
    pub regions: Vec<VectorRegion>,
    pub components: Vec<VectorComponent>,
    pub nodes: Vec<VectorNode>,
    pub boundaries: Vec<VectorBoundary>,
    pub stats: VectorStats,
    pub warnings: Vec<VectorWarning>,
    pub raster_validation: RasterValidation,
    pub revision: u64,
}
