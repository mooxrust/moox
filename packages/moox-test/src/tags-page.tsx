import { useQuery } from "@tanstack/react-query";

import { requestErrorMessage, retryUnlessAuthError } from "./request";
import { fetchTags } from "./tags";
import { fetchUiSpecification, listUi } from "./ui";

type TagsPageProps = {
  page: number;
  onPageChange: (page: number) => void;
  tagHref: (id: number) => string;
};

export function TagsPage({ page, onPageChange, tagHref }: TagsPageProps) {
  const specification = useQuery({
    queryKey: ["ui"],
    queryFn: fetchUiSpecification,
    retry: retryUnlessAuthError,
  });
  const tags = useQuery({
    queryKey: ["tags", page],
    queryFn: () => fetchTags(page),
    retry: retryUnlessAuthError,
  });
  const list = specification.data ? listUi(specification.data, "test", "tags") : null;
  const error = specification.error ?? tags.error;

  return (
    <section className="flex flex-col gap-4">
      <div>
        <h1 className="text-base font-medium">{list?.title ?? "Tags"}</h1>
        <p className="mt-1 text-sm text-muted-foreground">{list?.description ?? ""}</p>
      </div>
      {specification.isPending || tags.isPending ? (
        <p className="text-sm">Loading /api/admin/v1/test/tags…</p>
      ) : null}
      {error ? <p className="text-sm">{requestErrorMessage(error)}</p> : null}
      {tags.data && list ? (
        <>
          <table className="w-full text-left text-sm">
            <thead className="text-muted-foreground">
              <tr className="border-b">
                {list.columns.map((column) => (
                  <th key={column.field} className="py-2 pr-4 font-medium">
                    {column.label}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {tags.data.data.map((tag) => (
                <tr key={tag.id} className="border-b">
                  {list.columns.map((column) => (
                    <td key={column.field} className="py-2 pr-4">
                      {column.field === "name" ? (
                        <a className="underline-offset-4 hover:underline" href={tagHref(tag.id)}>
                          {tag.name}
                        </a>
                      ) : (
                        tagValue(tag, column.field)
                      )}
                    </td>
                  ))}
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

function tagValue(tag: { name: string; slug: string }, field: string): string {
  if (field === "name") {
    return tag.name;
  }
  if (field === "slug") {
    return tag.slug;
  }
  return "";
}
