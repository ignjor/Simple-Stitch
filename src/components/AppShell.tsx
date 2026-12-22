import { useEffect, useRef, useState } from "react";
import { NavLink, Outlet, useLocation } from "react-router";
import { House, ImagePlus, LampDesk, PanelLeftClose, PanelLeftOpen  } from "lucide-react";

import "../styles/app-shell.css";

const DESKTOP_MEDIA_QUERY = "(min-width: 1024px)";
const IMAGE_STEP_PATH = "/nuevo-proyecto/imagen";

export function isImageStepRoute(pathname: string): boolean {
  return pathname === IMAGE_STEP_PATH || pathname.startsWith(`${IMAGE_STEP_PATH}/`);
}

function getIsDesktopViewport(): boolean {
  if (typeof window === "undefined" || typeof window.matchMedia !== "function") {
    return true;
  }
  return window.matchMedia(DESKTOP_MEDIA_QUERY).matches;
}

/**
 * Shell común de la aplicación: sidebar vertical de altura completa en
 * escritorio (expandida o rail contraído) y menú drawer con botón hamburguesa
 * independiente en ventanas estrechas.
 */
export default function AppShell() {
  const location = useLocation();
  const [isDesktop, setIsDesktop] = useState<boolean>(getIsDesktopViewport);
  const [isNavOpen, setIsNavOpen] = useState(false);
  const [isSidebarCollapsed, setIsSidebarCollapsed] = useState<boolean>(() =>
    isImageStepRoute(location.pathname),
  );
  const lastNavigationRef = useRef<string>(`${location.pathname}::${location.key}`);

  useEffect(() => {
    if (typeof window === "undefined" || typeof window.matchMedia !== "function") {
      return;
    }

    const mediaQuery = window.matchMedia(DESKTOP_MEDIA_QUERY);
    const handleViewportChange = (event: MediaQueryListEvent) => {
      setIsDesktop(event.matches);
      setIsNavOpen(false);
    };

    setIsDesktop(mediaQuery.matches);
    mediaQuery.addEventListener("change", handleViewportChange);

    return () => {
      mediaQuery.removeEventListener("change", handleViewportChange);
    };
  }, []);

  useEffect(() => {
    const navigationId = `${location.pathname}::${location.key}`;
    if (lastNavigationRef.current === navigationId) {
      return;
    }
    lastNavigationRef.current = navigationId;

    setIsNavOpen(false);
    if (isImageStepRoute(location.pathname)) {
      setIsSidebarCollapsed(true);
    }
  }, [location.key, location.pathname]);

  useEffect(() => {
    if (!isNavOpen || typeof window === "undefined") {
      return;
    }

    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        setIsNavOpen(false);
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => {
      window.removeEventListener("keydown", handleKeyDown);
    };
  }, [isNavOpen]);

  const navLinkClass = ({ isActive }: { isActive: boolean }) =>
    `nav-item${isActive ? " is-active" : ""}`;

  const handleNavItemClick = () => {
    setIsNavOpen(false);
  };

  const handleSidebarToggle = () => {
    if (isDesktop) {
      setIsSidebarCollapsed((collapsed) => !collapsed);
      return;
    }
    setIsNavOpen(false);
  };

  const shellClassName = [
    "shell",
    isSidebarCollapsed ? "is-sidebar-collapsed" : "",
    isNavOpen ? "is-nav-open" : "",
  ]
    .filter(Boolean)
    .join(" ");

  return (
    <div className={shellClassName}>
      <button
        type="button"
        className="btn btn--ghost btn--icon shell__menu-toggle"
        aria-label="Abrir navegación"
        aria-expanded={isNavOpen}
        aria-controls="main-navigation"
        onClick={() => setIsNavOpen(true)}
      >
        <PanelLeftOpen size={18} aria-hidden="true" />
      </button>

      <aside
        className="shell__sidebar"
        id="main-navigation"
        aria-label="Navegación principal"
      >
        <div className="shell__brand">
          <button
            type="button"
            className="shell__brand-expand"
            aria-label="Expandir navegación"
            aria-expanded={false}
            aria-controls="main-navigation"
            title="Expandir navegación"
            onClick={() => setIsSidebarCollapsed(false)}
          >
            <span
              className="shell__brand-icon shell__brand-icon--mark"
              aria-hidden="true"
            >
              <LampDesk size={17} />
            </span>
            <span
              className="shell__brand-icon shell__brand-icon--menu"
              aria-hidden="true"
            >
              <PanelLeftOpen size={17} />
            </span>
          </button>

          <div className="shell__brand-identity">
            <span className="shell__brand-mark" aria-hidden="true">
              <LampDesk size={17} />
            </span>
            <span className="shell__brand-name">Simple Stitch</span>
          </div>

          <button
            type="button"
            className="btn btn--ghost btn--icon shell__sidebar-toggle"
            aria-label={isDesktop ? "Contraer navegación" : "Cerrar navegación"}
            aria-expanded={isDesktop ? !isSidebarCollapsed : isNavOpen}
            aria-controls="main-navigation"
            title={isDesktop ? "Contraer navegación" : "Cerrar navegación"}
            onClick={handleSidebarToggle}
          >

              <PanelLeftClose size={17} aria-hidden="true" />
          </button>
        </div>

        <nav className="shell__nav" aria-label="Secciones">
          <div className="shell__nav-group">
            <NavLink to="/" end className={navLinkClass} onClick={handleNavItemClick}>
              <House size={17} aria-hidden="true" />
              <span>Inicio</span>
            </NavLink>
            <NavLink
              to="/nuevo-proyecto"
              className={navLinkClass}
              onClick={handleNavItemClick}
            >
              <ImagePlus size={17} aria-hidden="true" />
              <span>Nuevo proyecto</span>
            </NavLink>
          </div>
        </nav>

        <div className="shell__sidebar-footer">
          <div className="shell__status-text">
            <span>Desarrollado por Ignacio Jorquera</span>
            <a
              className="shell__contact-link"
              href="mailto:ignaciojorqueradiaz.ij@gmail.com"
            >
              ignaciojorqueradiaz.ij@gmail.com
            </a>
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
