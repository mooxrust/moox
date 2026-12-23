import { createFileRoute } from "@tanstack/react-router";
import { TagPage } from "moox-test";

export const Route = createFileRoute("/tags/$tagId")({
  component: TagRoute,
});

function TagRoute() {
  const { tagId } = Route.useParams();

  return (
    <TagPage
      tagId={tagId}
      tagsHref="/tags"
      postHref={(id) => `/posts/${id}`}
    />
  );
}
