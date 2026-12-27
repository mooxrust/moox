import { useQuery } from "@tanstack/react-query";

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
        <p className="text-sm">Loading /api/admin/v1/test/posts…</p>
      ) : null}
      {error ? <p className="text-sm">{requestErrorMessage(error)}</p> : null}
      {posts.data && list ? (
        <>
          <table className="w-full text-left text-sm">
            <thead className="text-muted-foreground">
              <tr className="border-b">
                {list.columns.map((column) => (
                  <th key={column.field} className="py-2 pr-4 font-medium">
                    {column.label}
                  </th>
                ))}
                <th className="py-2 font-medium">Tags</th>
              </tr>
            </thead>
            <tbody>
              {posts.data.data.map((post) => (
                <tr key={post.id} className="border-b">
                  {list.columns.map((column) => (
                    <td key={column.field} className="py-2 pr-4">
                      {column.field === "title" ? (
                        <a className="underline-offset-4 hover:underline" href={postHref(post.id)}>
                          {post.title}
                        </a>
                      ) : (
                        postValue(post, column.field)
                      )}
                    </td>
                  ))}
                  <td className="py-2">{(post.tags ?? []).map((tag) => tag.name).join(", ")}</td>
                </tr>
              ))}
            </tbody>
          </table>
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
      <button
        type="button"
        className="rounded-lg border px-2.5 py-1 disabled:opacity-50"
        disabled={page <= 1}
        onClick={() => onPageChange(page - 1)}
      >
        Previous
      </button>
      <span className="text-muted-foreground">
        Page {page} of {lastPage} · {total} posts
      </span>
      <button
        type="button"
        className="rounded-lg border px-2.5 py-1 disabled:opacity-50"
        disabled={page >= lastPage}
        onClick={() => onPageChange(page + 1)}
      >
        Next
      </button>
    </div>
  );
}
