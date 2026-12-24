import { Link, Outlet, useLocation } from "react-router";

import { useProjectStore } from "../../stores/projectStore";
import { NEW_PROJECT_STEPS, type NewProjectStepId } from "./steps";
import "../../styles/new-project.css";

/**
 * Layout del flujo de nuevo proyecto: indicador de pasos y salida a
 * procesamiento. Los pasos que requieren imagen importada se muestran
 * deshabilitados hasta cumplir el requisito.
 */
export default function NewProjectLayout() {
  const location = useLocation();
  const hasSource = useProjectStore((state) => state.source !== null);
  const hasHoop = useProjectStore((state) => state.selectedHoopId !== null);
  const hasDesignSize = useProjectStore((state) => state.designSize !== null);

  const currentStepId = NEW_PROJECT_STEPS.find((step) =>
    location.pathname.startsWith(step.path),
  )?.id;

  const isStepAvailable = (stepId: NewProjectStepId) => {
    if (stepId === "import") return true;
    if (stepId === "vectorization") return hasSource && hasHoop && hasDesignSize;
    return hasSource;
  };

  return (
    <div className="new-project">
      <nav className="flow-steps" aria-label="Pasos del nuevo proyecto">
        <ol className="flow-steps__list">
          {NEW_PROJECT_STEPS.map((step, index) => {
            const isCurrent = step.id === currentStepId;
            const isAvailable = isStepAvailable(step.id);
            const className = `flow-step${isCurrent ? " is-current" : ""}${
              !isAvailable ? " is-disabled" : ""
            }`;

            return (
              <li className="flow-steps__item" key={step.id}>
                <span className="flow-step__index" aria-hidden="true">
                  {index + 1}
                </span>
                {isCurrent || !isAvailable ? (
                  <span className={className} aria-current={isCurrent ? "step" : undefined}>
                    {step.label}
                  </span>
                ) : (
                  <Link className={className} to={step.path}>
                    {step.label}
                  </Link>
                )}
              </li>
            );
          })}
        </ol>
      </nav>

      <Outlet />
    </div>
  );
}
