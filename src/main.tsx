import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { RelayProvider } from "./lib/store";
import "./styles.css";

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <RelayProvider>
      <App />
    </RelayProvider>
  </React.StrictMode>,
);
