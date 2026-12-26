import { useQuery } from "@tanstack/react-query";

import { fetchTags } from "./tags";

type TagsPageProps = {
  page: number;
  onPageChange: (page: number) => void;
  tagHref: (id: number) => string;
};

export function TagsPage({ page, onPageChange, tagHref }: TagsPageProps) {
  const tags = useQuery({
    queryKey: ["tags", page],
    queryFn: () => fetchTags(page),
  });

  return (
    <section className="flex flex-col gap-4">
      <div>
        <h1 className="text-base font-medium">Tags</h1>
        <p className="mt-1 text-sm text-muted-foreground">
          Seeded tags from the moox-test crate API.
        </p>
      </div>
      {tags.isPending ? <p className="text-sm">Loading /api/admin/v1/test/tags…</p> : null}
      {tags.isError ? <p className="text-sm">{tags.error.message}</p> : null}
      {tags.data ? (
        <>
          <table className="w-full text-left text-sm">
            <thead className="text-muted-foreground">
              <tr className="border-b">
                <th className="py-2 pr-4 font-medium">Name</th>
                <th className="py-2 font-medium">Slug</th>
              </tr>
            </thead>
            <tbody>
              {tags.data.data.map((tag) => (
                <tr key={tag.id} className="border-b">
                  <td className="py-2 pr-4">
                    <a className="underline-offset-4 hover:underline" href={tagHref(tag.id)}>
                      {tag.name}
                    </a>
                  </td>
                  <td className="py-2 text-muted-foreground">{tag.slug}</td>
                </tr>
              ))}
            </tbody>
          </table>
          <div className="flex items-center gap-3 text-sm">
            <button
              type="button"
              className="rounded-lg border px-2.5 py-1 disabled:opacity-50"
              disabled={tags.data.meta.current_page <= 1}
              onClick={() => onPageChange(tags.data.meta.current_page - 1)}
            >
              Previous
            </button>
            <span className="text-muted-foreground">
              Page {tags.data.meta.current_page} of {tags.data.meta.last_page} ·{" "}
              {tags.data.meta.total} tags
            </span>
            <button
              type="button"
              className="rounded-lg border px-2.5 py-1 disabled:opacity-50"
              disabled={tags.data.meta.current_page >= tags.data.meta.last_page}
              onClick={() => onPageChange(tags.data.meta.current_page + 1)}
            >
              Next
            </button>
          </div>
        </>
      ) : null}
    </section>
  );
}
