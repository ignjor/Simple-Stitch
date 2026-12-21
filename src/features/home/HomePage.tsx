import { useNavigate } from "react-router";
import { FolderOpen, ImagePlus } from "lucide-react";

import "./home.css";

const STAGE_STEPS = [
  {
    title: "Importar imagen",
    text: "PNG, JPG/JPEG o WebP estático hasta 4096 px por lado, 12 MP y 64 MB.",
  },
  {
    title: "Procesar imagen",
    text: "Elimina fondo exterior y regiones interiores, retoca con goma o restauración, ajusta color, tono y detalle con zoom y deshacer.",
  },
  {
    title: "Elegir bastidor",
    text: "Selecciona un área útil documentada; los favoritos se guardan y aparecen primero.",
  },
];

/**
 * Pantalla de inicio: acceso a nuevo proyecto y empty state honesto de
 * proyectos recientes (todavía no existe persistencia de proyectos).
 */
export default function HomePage() {
  const navigate = useNavigate();

  return (
    <div className="home-page">
      <header className="page-head">
        <div>
          <h1 className="page-head__title">Inicio</h1>
          <p className="page-head__text">
            Prepara una imagen para bordar: importa el archivo, procesa el
            resultado sobre una copia de trabajo y elige el área del bastidor.
          </p>
        </div>
        <button
          type="button"
          className="btn btn--primary"
          onClick={() => navigate("/nuevo-proyecto/imagen")}
        >
          <ImagePlus size={16} aria-hidden="true" />
          Nuevo proyecto
        </button>
      </header>

      <section className="home-section" aria-labelledby="recent-projects-heading">
        <div className="home-section__head">
          <h2 className="home-section__title" id="recent-projects-heading">
            Proyectos recientes
          </h2>
          <p className="home-section__text">
            Aquí aparecerán los proyectos cuando el guardado esté disponible.
          </p>
        </div>

        <div className="card">
          <div className="empty-state">
            <div className="empty-state__head">
              <FolderOpen size={18} aria-hidden="true" />
              <p className="empty-state__title">Todavía no hay proyectos guardados</p>
            </div>
            <p className="empty-state__text">
              El guardado de proyectos llegará en una etapa posterior. Puedes
              preparar una imagen ahora; los ajustes se mantienen mientras la
              aplicación permanezca abierta.
            </p>
            <div className="empty-state__actions">
              <button
                type="button"
                className="btn btn--secondary"
                onClick={() => navigate("/nuevo-proyecto/imagen")}
              >
                Preparar una imagen
              </button>
            </div>
          </div>
        </div>
      </section>

      <section className="home-section" aria-labelledby="stage-heading">
        <div className="home-section__head">
          <h2 className="home-section__title" id="stage-heading">
            Qué incluye esta etapa
          </h2>
        </div>

        <ol className="stage-flow">
          {STAGE_STEPS.map((step, index) => (
            <li className="stage-flow__item" key={step.title}>
              <span className="stage-flow__index" aria-hidden="true">
                {index + 1}
              </span>
              <div className="stage-flow__body">
                <strong>{step.title}</strong>
                <span>{step.text}</span>
              </div>
            </li>
          ))}
        </ol>

        <p className="home-note">
          La vectorización, la edición de contornos, la generación de puntadas y
          la exportación PES estarán disponibles en etapas posteriores.
        </p>
      </section>
    </div>
  );
}
