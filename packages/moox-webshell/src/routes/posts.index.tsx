import { createFileRoute, useNavigate } from "@tanstack/react-router";
import { PostsPage } from "moox-test";

type PostsSearch = {
  page: number;
};

export const Route = createFileRoute("/posts/")({
  validateSearch: (search: Record<string, unknown>): PostsSearch => ({
    page: parsePage(search.page),
  }),
  component: PostsRoute,
});

function PostsRoute() {
  const { page } = Route.useSearch();
  const navigate = useNavigate({ from: "/posts/" });

  return (
    <PostsPage
      page={page}
      onPageChange={(nextPage) => {
        void navigate({ search: { page: nextPage } });
      }}
      postHref={(id) => `/posts/${id}`}
    />
  );
}

function parsePage(value: unknown): number {
  if (typeof value === "number" && Number.isInteger(value) && value > 0) {
    return value;
  }
  if (typeof value === "string") {
    const parsed = Number.parseInt(value, 10);
    if (Number.isInteger(parsed) && parsed > 0) {
      return parsed;
    }
  }
  return 1;
}
