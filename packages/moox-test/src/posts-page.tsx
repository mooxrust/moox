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

import { formatTimestamp } from "./format";
import { fetchPosts, type Post } from "./posts";
import { requestErrorMessage, retryUnlessAuthError } from "./request";
import { fetchUiSpecification, listUi } from "./ui";

type PostsPageProps = {
  page: number;
  onPageChange: (page: number) => void;
  postHref: (id: number) => string;
};

export function PostsPage({ page, onPageChange, postHref }: PostsPageProps) {
  const specification = useQuery({
    queryKey: ["ui"],
    queryFn: fetchUiSpecification,
    retry: retryUnlessAuthError,
  });
  const posts = useQuery({
    queryKey: ["posts", page],
    queryFn: () => fetchPosts(page),
    retry: retryUnlessAuthError,
  });
  const list = specification.data ? listUi(specification.data, "test", "posts") : null;
  const error = specification.error ?? posts.error;

  return (
    <section className="flex flex-col gap-4">
      <div>
        <h1 className="text-base font-medium">{list?.title ?? "Posts"}</h1>
        <p className="mt-1 text-sm text-muted-foreground">{list?.description ?? ""}</p>
      </div>
      {specification.isPending || posts.isPending ? (
        <Loading>Loading /api/admin/v1/test/posts…</Loading>
      ) : null}
      {error ? <ErrorState>{requestErrorMessage(error)}</ErrorState> : null}
      {posts.data && list && posts.data.data.length === 0 ? <Empty>No posts yet.</Empty> : null}
      {posts.data && list && posts.data.data.length > 0 ? (
        <>
          <Table>
            <TableHeader>
              <TableRow>
                {list.columns.map((column) => (
                  <TableHead key={column.field}>{column.label}</TableHead>
                ))}
                <TableHead>Tags</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {posts.data.data.map((post) => (
                <TableRow key={post.id}>
                  {list.columns.map((column) => (
                    <TableCell key={column.field}>
                      {column.field === "title" ? (
                        <a className="underline-offset-4 hover:underline" href={postHref(post.id)}>
                          {post.title}
                        </a>
                      ) : (
                        postValue(post, column.field)
                      )}
                    </TableCell>
                  ))}
                  <TableCell>{(post.tags ?? []).map((tag) => tag.name).join(", ")}</TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
          <Pager
            page={posts.data.meta.current_page}
            lastPage={posts.data.meta.last_page}
            total={posts.data.meta.total}
            onPageChange={onPageChange}
          />
        </>
      ) : null}
    </section>
  );
}

function postValue(post: Post, field: string): string {
  if (field === "title") {
    return post.title;
  }
  if (field === "slug") {
    return post.slug;
  }
  if (field === "body") {
    return post.body;
  }
  if (field === "published_at") {
    return formatTimestamp(post.published_at);
  }
  if (field === "created_at") {
    return formatTimestamp(post.created_at);
  }
  if (field === "updated_at") {
    return formatTimestamp(post.updated_at);
  }
  return "";
}

type PagerProps = {
  page: number;
  lastPage: number;
  total: number;
  onPageChange: (page: number) => void;
};

function Pager({ page, lastPage, total, onPageChange }: PagerProps) {
  return (
    <div className="flex items-center gap-3 text-sm">
      <Button
        variant="outline"
        disabled={page <= 1}
        onClick={() => onPageChange(page - 1)}
      >
        Previous
      </Button>
      <span className="text-muted-foreground">
        Page {page} of {lastPage} · {total} posts
      </span>
      <Button
        variant="outline"
        disabled={page >= lastPage}
        onClick={() => onPageChange(page + 1)}
      >
        Next
      </Button>
    </div>
  );
}
