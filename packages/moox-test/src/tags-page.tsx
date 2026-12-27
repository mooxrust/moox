import { useQuery } from "@tanstack/react-query";
import {
  Button,
  Empty,
  ErrorState,
  Loading,
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "moox-admin";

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
        <Loading>Loading /api/admin/v1/test/tags…</Loading>
      ) : null}
      {error ? <ErrorState>{requestErrorMessage(error)}</ErrorState> : null}
      {tags.data && list && tags.data.data.length === 0 ? <Empty>No tags yet.</Empty> : null}
      {tags.data && list && tags.data.data.length > 0 ? (
        <>
          <Table>
            <TableHeader>
              <TableRow>
                {list.columns.map((column) => (
                  <TableHead key={column.field}>{column.label}</TableHead>
                ))}
              </TableRow>
            </TableHeader>
            <TableBody>
              {tags.data.data.map((tag) => (
                <TableRow key={tag.id}>
                  {list.columns.map((column) => (
                    <TableCell key={column.field}>
                      {column.field === "name" ? (
                        <a className="underline-offset-4 hover:underline" href={tagHref(tag.id)}>
                          {tag.name}
                        </a>
                      ) : (
                        tagValue(tag, column.field)
                      )}
                    </TableCell>
                  ))}
                </TableRow>
              ))}
            </TableBody>
          </Table>
          <div className="flex items-center gap-3 text-sm">
            <Button
              variant="outline"
              disabled={tags.data.meta.current_page <= 1}
              onClick={() => onPageChange(tags.data.meta.current_page - 1)}
            >
              Previous
            </Button>
            <span className="text-muted-foreground">
              Page {tags.data.meta.current_page} of {tags.data.meta.last_page} ·{" "}
              {tags.data.meta.total} tags
            </span>
            <Button
              variant="outline"
              disabled={tags.data.meta.current_page >= tags.data.meta.last_page}
              onClick={() => onPageChange(tags.data.meta.current_page + 1)}
            >
              Next
            </Button>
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
