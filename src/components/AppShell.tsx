import { useEffect, useState } from "react";
import { NavLink, Outlet, useLocation } from "react-router";
import { House, ImagePlus, Menu, LampDesk, X } from "lucide-react";

import "../styles/app-shell.css";

/**
 * Shell común de la aplicación: sidebar con identidad Simple Stitch,
 * navegación principal y contenedor con gutters del sistema visual existente.
 */
export default function AppShell() {
  const [isNavOpen, setIsNavOpen] = useState(false);
  const location = useLocation();

  useEffect(() => {
    setIsNavOpen(false);
  }, [location.pathname]);

  const navLinkClass = ({ isActive }: { isActive: boolean }) =>
    `nav-item${isActive ? " is-active" : ""}`;

  return (
    <div className={`shell${isNavOpen ? " is-nav-open" : ""}`}>
      <header className="shell__topbar">
        <button
          type="button"
          className="btn btn--ghost btn--icon shell__nav-toggle"
          aria-label={isNavOpen ? "Cerrar navegación" : "Abrir navegación"}
          aria-expanded={isNavOpen}
          aria-controls="main-navigation"
          onClick={() => setIsNavOpen((open) => !open)}
        >
          {isNavOpen ? <X size={18} /> : <Menu size={18} />}
        </button>
        <span className="shell__topbar-brand">
          <LampDesk size={17} aria-hidden="true" />
          Simple Stitch
        </span>
      </header>

      <aside className="shell__sidebar" id="main-navigation" aria-label="Navegación principal">
        <div className="shell__brand">
          <span className="shell__brand-mark" aria-hidden="true">
            <LampDesk size={17} />
          </span>
          <span>Simple Stitch</span>
        </div>

        <nav className="shell__nav" aria-label="Secciones">
          <div className="shell__nav-group">
            <NavLink to="/" end className={navLinkClass}>
              <House size={17} aria-hidden="true" />
              <span>Inicio</span>
            </NavLink>
            <NavLink to="/nuevo-proyecto" className={navLinkClass}>
              <ImagePlus size={17} aria-hidden="true" />
              <span>Nuevo proyecto</span>
            </NavLink>
          </div>
        </nav>

        <div className="shell__sidebar-footer">
          <div className="shell__status-text">
            <span>Desarrollado por Ignacio Jorquera</span>
          </div>
        </div>
      </aside>

      {isNavOpen && (
        <div
          className="shell__scrim"
          aria-hidden="true"
          onClick={() => setIsNavOpen(false)}
        />
      )}

      <main className="shell__main">
        <div className="shell__container">
          <Outlet />
        </div>
      </main>
    </div>
  );
}
