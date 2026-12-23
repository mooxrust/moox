import { createFileRoute } from "@tanstack/react-router";
import { DashboardPage } from "datio-worker";

export const Route = createFileRoute("/")({
  component: DashboardPage,
});
