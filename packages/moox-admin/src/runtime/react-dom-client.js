import * as clientNamespace from "react-dom/client";

const client = clientNamespace.default ?? clientNamespace;

export const createRoot = client.createRoot;
export const hydrateRoot = client.hydrateRoot;
export const version = client.version;
