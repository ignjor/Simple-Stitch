# Memory Bank — Simple Stitch

## Mapa documental

| Documento | Propósito |
|---|---|
| [active-context.md](active-context.md) | Estado actual de la Fase 1.4 y siguiente paso. |
| [architecture.md](architecture.md) | Arquitectura real React ↔ Tauri ↔ Rust y módulos. |
| [tech-context.md](tech-context.md) | Stack, versiones verificadas y comandos. |
| [progress.md](progress.md) | Hitos de la primera entrega. |

## Fuentes primarias

- `DATA/DATA.md`: producto, alcance, catálogo de bastidores y límites técnicos.
- `README.md`: estado exacto implementado, arquitectura, pipeline, pruebas y limitaciones.
- `PRODUCT.md` / `DESIGN.md`: contexto de producto y sistema visual (Impeccable).
- `src-tauri/src/image_processing/`: motor de imagen independiente de Tauri.
- `src/domain/hoops.ts`: catálogo de bastidores; `src/stores/projectStore.ts`: estado y secuencia de peticiones.

## Lectura proporcional

- Cambios de imagen/procesado: `architecture.md`, `src-tauri/src/image_processing/`, pruebas del módulo.
- Cambios de vectorización: `architecture.md`, `src-tauri/src/vector/`, `src/features/vectorization/`, `src/domain/vectorDocument.ts`, `src/stores/vectorStore.ts` y pruebas asociadas.
- Cambios de UI: `DESIGN.md`, `src/styles/`, feature afectada y detector de Impeccable.
- Cambios de bastidores/estado: `src/domain/hoops.ts`, `src/stores/` y pruebas Vitest.
