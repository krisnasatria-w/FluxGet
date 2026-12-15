import { StrictMode } from "react";
import ReactDOM from "react-dom/client";
import { isTauri } from "@tauri-apps/api/core";
import { error as logError } from "@tauri-apps/plugin-log";
import App from "./App";

function reportUiFailure() {
  if (!isTauri()) {
    return;
  }

  void logError("An unhandled UI error occurred").catch(() => {
    console.error("Could not write the UI error to the FluxGet log.");
  });
}

window.addEventListener("error", reportUiFailure);
window.addEventListener("unhandledrejection", reportUiFailure);

const rootElement = document.getElementById("root");
if (!rootElement) {
  throw new Error("The application root element is missing.");
}

ReactDOM.createRoot(rootElement).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
