
import { useState } from "react";
import { NavLink } from "react-router";
import { open } from "@tauri-apps/plugin-dialog";

import {
  Scissors,
  House,
  FolderOpen,
  ImagePlus,
  Layers3,
  Cpu,
  Sparkles,
  FileImage,
  ArrowRight,
  CheckCircle2,
} from "lucide-react";

import "./HomePage.css";

export default function HomePage() {
  const [selectedImage, setSelectedImage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function handleNewProject() {
    setError(null);

    try {
      const selected = await open({
        multiple: false,
        directory: false,
        filters: [
          {
            name: "Imágenes",
            extensions: ["png", "jpg", "jpeg", "webp"],
          },
        ],
      });

      if (typeof selected !== "string") return;

      const fileName = selected.split(/[\\/]/).pop() || selected;

      setSelectedImage(fileName);
    } catch (err) {
      console.error("Error al seleccionar imagen:", err);
      setError("No fue posible abrir el selector de imágenes.");
    }
  }

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand">
          <div className="brand-icon">
            <Scissors size={21} />
          </div>

          <div>
            <h2>Simple Stitch</h2>
          </div>
        </div>

        <div className="sidebar-section">
          <span className="sidebar-label">GENERAL</span>

          <NavLink to="/" className="sidebar-link active">
            <House size={18} />
            <span>Inicio</span>
          </NavLink>

          <div className="sidebar-link disabled">
            <FolderOpen size={18} />
            <span>Mis proyectos</span>
            <span className="coming-soon">Pronto</span>
          </div>
        </div>

        <div className="sidebar-footer">
          <div className="status-dot" />
          <div>
            <strong>Motor local</strong>
            <span>Procesamiento en el equipo</span>
          </div>
        </div>
      </aside>

      <main className="main-area">
        <header className="topbar">
          <span className="breadcrumb">
          </span>
        </header>

        <div className="home-content">
          <section className="welcome-header">
            <div>
              <h1>Bienvenido a Simple Stitch</h1>
              <p>
                Prepara tus imágenes, edita tus diseños y conviértelos
                en archivos de bordado.
              </p>
            </div>
          </section>

          <section className="hero-panel">
            <div className="hero-content">
              <div className="hero-tag">
                <Sparkles size={15} />
                DIGITALIZACIÓN DE BORDADOS
              </div>

              <h2>
                De una imagen a un diseño
                <br />
                listo para bordar.
              </h2>

              <p>
                Comienza importando una imagen. Podrás procesarla,
                reducir sus colores, vectorizarla y configurar
                sus puntadas.
              </p>

              <button
                className="primary-button"
                onClick={handleNewProject}
              >
                <ImagePlus size={18} />
                Nuevo proyecto
                <ArrowRight size={17} />
              </button>
            </div>

            <div className="hero-visual">
              <div className="visual-icon">
                <Scissors size={42} strokeWidth={1.3} />
              </div>

              <div className="visual-caption">
                <span>FLUJO DE TRABAJO</span>

                <div className="visual-steps">
                  <span>Imagen</span>
                  <ArrowRight size={14} />
                  <span>Vectores</span>
                  <ArrowRight size={14} />
                  <span>Puntadas</span>
                </div>
              </div>
            </div>
          </section>

          {error && (
            <div className="error-message">
              {error}
            </div>
          )}

          {selectedImage && (
            <div className="selected-file">
              <CheckCircle2 size={19} />
              <div>
                <strong>{selectedImage}</strong>
                <span>
                  Imagen seleccionada. El procesamiento se
                  implementará en la siguiente etapa.
                </span>
              </div>
            </div>
          )}

          <section className="workflow-section">
            <div className="section-heading">
              <div>
                <h2>Flujo de trabajo</h2>
                <p>Las etapas de creación de un bordado.</p>
              </div>
            </div>

            <div className="workflow-grid">
              <div className="workflow-card">
                <div className="workflow-icon">
                  <FileImage size={21} />
                </div>
                <span className="step-number">01</span>
                <h3>Imagen</h3>
                <p>Importación y procesamiento de imágenes.</p>
              </div>

              <div className="workflow-card">
                <div className="workflow-icon">
                  <Layers3 size={21} />
                </div>
                <span className="step-number">02</span>
                <h3>Vectorización</h3>
                <p>Creación y edición de regiones y colores.</p>
              </div>

              <div className="workflow-card">
                <div className="workflow-icon">
                  <Scissors size={21} />
                </div>
                <span className="step-number">03</span>
                <h3>Bordado</h3>
                <p>Configuración y generación de puntadas.</p>
              </div>

              <div className="workflow-card">
                <div className="workflow-icon">
                  <Cpu size={21} />
                </div>
                <span className="step-number">04</span>
                <h3>Exportación</h3>
                <p>Validación y generación del archivo PES.</p>
              </div>
            </div>
          </section>

          <section className="projects-section">
            <div className="section-heading">
              <div>
                <h2>Proyectos recientes</h2>
                <p>Tus diseños y trabajos guardados.</p>
              </div>
            </div>

            <div className="empty-projects">
              <div className="empty-icon">
                <FolderOpen size={28} />
              </div>

              <h3>Aún no tienes proyectos</h3>
              <p>
                Tus proyectos aparecerán aquí cuando
                comiences a trabajar y guardes tus diseños.
              </p>

              <button
                className="secondary-button"
                onClick={handleNewProject}
              >
                <ImagePlus size={16} />
                Importar primera imagen
              </button>
            </div>
          </section>
        </div>
      </main>
    </div>
  );
}
