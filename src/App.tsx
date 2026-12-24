import { Navigate, Route, Routes } from "react-router";

import AppShell from "./components/AppShell";
import ScrollToTop from "./components/ScrollToTop";
import HomePage from "./features/home/HomePage";
import HoopStepPage from "./features/hoop-selection/HoopStepPage";
import ImportStepPage from "./features/image-import/ImportStepPage";
import ProcessingStepPage from "./features/image-processing/ProcessingStepPage";
import NewProjectLayout from "./features/new-project/NewProjectLayout";
import VectorizationStepPage from "./features/vectorization/VectorizationStepPage";

/**
 * Rutas de la SPA dentro de la ventana nativa: Inicio y flujo progresivo de
 * nuevo proyecto (importar → procesar → bastidor → vectorizar).
 */
function App() {
  return (
    <>
      <ScrollToTop />
      <Routes>
        <Route element={<AppShell />}>
          <Route path="/" element={<HomePage />} />
          <Route path="/nuevo-proyecto" element={<NewProjectLayout />}>
            <Route index element={<Navigate to="imagen" replace />} />
            <Route path="imagen" element={<ImportStepPage />} />
            <Route path="procesamiento" element={<ProcessingStepPage />} />
            <Route path="bastidor" element={<HoopStepPage />} />
            <Route path="vectorizacion" element={<VectorizationStepPage />} />
          </Route>
          <Route path="*" element={<Navigate to="/" replace />} />
        </Route>
      </Routes>
    </>
  );
}

export default App;
