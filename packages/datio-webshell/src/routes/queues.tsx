import { createFileRoute } from "@tanstack/react-router";
import { QueuesPage } from "datio-worker";

export const Route = createFileRoute("/queues")({
  component: QueuesPage,
});
