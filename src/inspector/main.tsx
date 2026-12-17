import React from "react";
import ReactDOM from "react-dom/client";
import { Inspector } from "./Inspector";
import "./inspector.css";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <Inspector />
  </React.StrictMode>,
);
