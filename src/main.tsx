import React from "react";
import ReactDOM from "react-dom/client";
import { HashRouter } from "react-router";
import { Toaster } from "sonner";

import App from "./App";
import "./styles/base.css";
import "./styles/app-shell.css";
import "./styles/content-gutters.css";
import "./index.css";

ReactDOM.createRoot(
  document.getElementById("root")!
).render(
  <React.StrictMode>
    <HashRouter>
      <App />
          <Toaster
            position="top-center"
            offset={16}
            toastOptions={{
              style: {
                fontFamily: 'var(--font)',
                fontSize: '14px',
              },
            }}
          />
    </HashRouter>
  </React.StrictMode>
);