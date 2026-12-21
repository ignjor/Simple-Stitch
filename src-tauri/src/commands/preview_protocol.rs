use tauri::http::{Request, Response, StatusCode, header};
use tauri::{Manager, Runtime, UriSchemeContext};

use crate::image_processing::session::{ImageStore, PreviewVariant};

/// Atiende las peticiones del protocolo local `stitch://`.
///
/// Rutas admitidas:
/// - `/preview/{source_id}/original`
/// - `/preview/{source_id}/result`
///
/// Solo se sirven previsualizaciones PNG mantenidas en memoria por el
/// `ImageStore`. No se aceptan rutas del sistema de archivos ni parámetros
/// arbitrarios. Las respuestas llevan `Cache-Control: no-store` para que el
/// WebView no reutilice una vista previa anterior.
pub fn handle_preview_request<R: Runtime>(
    ctx: UriSchemeContext<'_, R>,
    request: Request<Vec<u8>>,
) -> Response<Vec<u8>> {
    let path = request.uri().path();
    let segments: Vec<&str> = path.trim_matches('/').split('/').collect();

    let (source_id, variant) = match segments.as_slice() {
        ["preview", source_id, "original"] => (*source_id, PreviewVariant::Original),
        ["preview", source_id, "result"] => (*source_id, PreviewVariant::Result),
        _ => return empty_response(StatusCode::NOT_FOUND),
    };

    let store = ctx.app_handle().state::<ImageStore>();
    match store.preview(source_id, variant) {
        Some(bytes) => png_response((*bytes).clone()),
        None => empty_response(StatusCode::NOT_FOUND),
    }
}

fn png_response(body: Vec<u8>) -> Response<Vec<u8>> {
    let mut response = Response::new(body);
    *response.status_mut() = StatusCode::OK;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        header::HeaderValue::from_static("image/png"),
    );
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("no-store"),
    );
    response
}

fn empty_response(status: StatusCode) -> Response<Vec<u8>> {
    let mut response = Response::new(Vec::new());
    *response.status_mut() = status;
    response
}
