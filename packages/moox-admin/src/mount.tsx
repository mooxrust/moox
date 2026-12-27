import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { Overview } from "./overview";
import { Preview } from "./preview";

export function mountOverview(node: HTMLElement) {
  createRoot(node).render(
    <StrictMode>
      <Overview />
    </StrictMode>,
  );
}

export function mountPreview(node: HTMLElement) {
  createRoot(node).render(
    <StrictMode>
      <Preview />
    </StrictMode>,
  );
}
