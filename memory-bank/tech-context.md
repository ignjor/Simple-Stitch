# Contexto técnico

## Versiones verificadas en este entorno

- Windows 10/11 (objetivo), WebView2.
- Node 22.22.3 · npm 10.9.8.
- Rust/rustc/cargo 1.100.1 (edition 2024).
- Tauri 2.13.1 · `@tauri-apps/api` 2 · `@tauri-apps/plugin-dialog` 2.9.
- React 19.1 · TypeScript 6.0 · Vite 8.4 · React Router 8.5 · Zustand 5.1 · Sonner 2.0 · Lucide React 1.94.
- Rust crates añadidos: `image` 0.25.10 (MSRV 1.88; features png/jpeg/webp), `libimgquant` 3.0.0 (MSRV 1.85; default-features=false), `thiserror` 2.
- Pruebas frontend: Vitest 5.1.2 (devDependency añadida); sin jsdom ni testing-library.

## Configuración relevante

- Ventana Tauri: 1180×780, mínimo 940×640, centrada.
- Capabilities: `core:default`, `opener:default`, `dialog:allow-open`. Sin plugin de sistema de archivos.
- CSP `null` (se mantiene la configuración existente).
- Estilos globales importados en `src/main.tsx`: `styles/base.css`, `styles/app-shell.css`, `styles/content-gutters.css`, `index.css`.
- `--ink-4` ajustado a `#6b6b74` (AA 4.88:1 sobre `--paper`).

## Comandos

```powershell
npm run tauri dev / build
npm run dev / build / typecheck / test
cd src-tauri; cargo test / cargo fmt --check / cargo clippy --all-targets
C:\Users\ignac\.agents\skills\impeccable\scripts\impeccable.cmd detect src
```
