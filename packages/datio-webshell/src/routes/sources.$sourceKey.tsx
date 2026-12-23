import { createFileRoute } from "@tanstack/react-router";
import { SourcePage } from "datio-worker";

export const Route = createFileRoute("/sources/$sourceKey")({
  component: SourceRoute,
});

function SourceRoute() {
  const { sourceKey } = Route.useParams();
  return <SourcePage sourceKey={sourceKey} />;
}
