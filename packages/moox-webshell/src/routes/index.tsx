import { createFileRoute } from "@tanstack/react-router";
import { StatusPage } from "moox-test";

export const Route = createFileRoute("/")({
  component: StatusPage,
});
