import { createFileRoute } from "@tanstack/react-router";
import { PostPage } from "moox-test";

export const Route = createFileRoute("/posts/$postId")({
  component: PostRoute,
});

function PostRoute() {
  const { postId } = Route.useParams();

  return (
    <PostPage
      postId={postId}
      postsHref="/posts"
      tagHref={(id) => `/tags/${id}`}
    />
  );
}
