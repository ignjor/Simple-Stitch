import { useNavigate } from "react-router";
import { FolderOpen, ImagePlus } from "lucide-react";

import "../../styles/home.css";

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
            resultado, elige el área del bastidor y convierte el resultado en PES listo para bordar.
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
            Aquí aparecen tus proyectos guardados y recientes.
          </p>
        </div>

        <div className="card">
          <div className="empty-state">
            <div className="empty-state__head">
              <FolderOpen size={18} aria-hidden="true" />
              <p className="empty-state__title">Todavía no hay proyectos guardados</p>
            </div>
            <p className="empty-state__text">
              El guardado de proyectos llegará en una etapa posterior.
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
    </div>
  );
}
