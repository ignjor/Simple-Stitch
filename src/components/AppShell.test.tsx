import { renderToStaticMarkup } from "react-dom/server";
import { MemoryRouter, Route, Routes } from "react-router";
import { describe, expect, it } from "vitest";

import AppShell, { isImageStepRoute } from "./AppShell";

function renderShellAt(initialEntry: string) {
  return renderToStaticMarkup(
    <MemoryRouter initialEntries={[initialEntry]}>
      <Routes>
        <Route element={<AppShell />}>
          <Route path="/" element={<div>Inicio</div>} />
          <Route path="/nuevo-proyecto/imagen" element={<h1>Importar imagen</h1>} />
          <Route
            path="/nuevo-proyecto/procesamiento"
            element={<h1>Procesamiento</h1>}
          />
          <Route path="/nuevo-proyecto/bastidor" element={<h1>Bastidor</h1>} />
          <Route
            path="/nuevo-proyecto/vectorizacion"
            element={<h1>Vectorización</h1>}
          />
        </Route>
      </Routes>
    </MemoryRouter>,
  );
}

describe("isImageStepRoute", () => {
  it("reconoce únicamente la ruta del paso 1 Imagen", () => {
    expect(isImageStepRoute("/nuevo-proyecto/imagen")).toBe(true);
    expect(isImageStepRoute("/nuevo-proyecto/imagen/")).toBe(true);
    expect(isImageStepRoute("/")).toBe(false);
    expect(isImageStepRoute("/nuevo-proyecto/procesamiento")).toBe(false);
    expect(isImageStepRoute("/nuevo-proyecto/bastidor")).toBe(false);
    expect(isImageStepRoute("/nuevo-proyecto/vectorizacion")).toBe(false);
  });
});

describe("AppShell", () => {
  it("no renderiza ningún header horizontal ni topbar", () => {
    const homeHtml = renderShellAt("/");
    const imageHtml = renderShellAt("/nuevo-proyecto/imagen");

    for (const html of [homeHtml, imageHtml]) {
      expect(html).not.toContain("<header");
      expect(html).not.toContain("shell__topbar");
    }
  });

  it("inicia expandida en escritorio fuera de /nuevo-proyecto/imagen", () => {
    for (const route of [
      "/",
      "/nuevo-proyecto/procesamiento",
      "/nuevo-proyecto/bastidor",
      "/nuevo-proyecto/vectorizacion",
    ]) {
      const html = renderShellAt(route);
      expect(html).toContain('class="shell"');
      expect(html).not.toContain("is-sidebar-collapsed");
      expect(html).toContain('aria-label="Contraer navegación"');
      expect(html).toContain('aria-expanded="true"');
    }
  });

  it("inicia contraída en escritorio al entrar a /nuevo-proyecto/imagen", () => {
    const html = renderShellAt("/nuevo-proyecto/imagen");

    expect(html).toContain('class="shell is-sidebar-collapsed"');
    expect(html).toContain('aria-label="Expandir navegación"');
    expect(html).toContain('title="Expandir navegación"');
    expect(html).toContain("shell__brand-icon--mark");
    expect(html).toContain("shell__brand-icon--menu");
    expect(html).toContain("<h1>Importar imagen</h1>");
  });

  it("mantiene el botón hamburguesa independiente sin logotipo para responsive", () => {
    const html = renderShellAt("/nuevo-proyecto/imagen");
    const buttonMatch = html.match(
      /<button[^>]*class="[^"]*shell__menu-toggle[^"]*"[^>]*>[\s\S]*?<\/button>/,
    );

    expect(buttonMatch).not.toBeNull();
    const buttonHtml = buttonMatch![0];
    expect(buttonHtml).toContain('aria-label="Abrir navegación"');
    expect(buttonHtml).toContain('aria-expanded="false"');
    expect(buttonHtml).toContain('aria-controls="main-navigation"');
    expect(buttonHtml).not.toContain("Simple Stitch");
  });

  it("conserva una sola navegación con los enlaces existentes y el pie de sidebar", () => {
    const html = renderShellAt("/");

    expect(html.match(/<nav\b/g)).toHaveLength(1);
    expect(html.match(/id="main-navigation"/g)).toHaveLength(1);
    expect(html).toContain("Inicio");
    expect(html).toContain("Nuevo proyecto");
    expect(html).toContain("Desarrollado por Ignacio Jorquera");
    expect(html).toContain('href="mailto:ignaciojorqueradiaz.ij@gmail.com"');
    expect(html).toContain("Correo de contacto");
  });
});
