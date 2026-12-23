import { createFileRoute, useNavigate } from "@tanstack/react-router";
import { TagsPage } from "moox-test";

type TagsSearch = {
  page: number;
};

export const Route = createFileRoute("/tags/")({
  validateSearch: (search: Record<string, unknown>): TagsSearch => ({
    page: parsePage(search.page),
  }),
  component: TagsRoute,
});

function TagsRoute() {
  const { page } = Route.useSearch();
  const navigate = useNavigate({ from: "/tags/" });

  return (
    <TagsPage
      page={page}
      onPageChange={(nextPage) => {
        void navigate({ search: { page: nextPage } });
      }}
      tagHref={(id) => `/tags/${id}`}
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
