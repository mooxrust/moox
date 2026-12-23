import { useQuery } from "@tanstack/react-query";

import { fetchPosts } from "./posts";

type PostsPageProps = {
  page: number;
  onPageChange: (page: number) => void;
  postHref: (id: number) => string;
};

export function PostsPage({ page, onPageChange, postHref }: PostsPageProps) {
  const posts = useQuery({
    queryKey: ["posts", page],
    queryFn: () => fetchPosts(page),
  });

  return (
    <section className="flex flex-col gap-4">
      <div>
        <h1 className="text-base font-medium">Posts</h1>
        <p className="mt-1 text-sm text-muted-foreground">
          Seeded posts from the moox-test crate API.
        </p>
      </div>
      {posts.isPending ? <p className="text-sm">Loading /api/posts…</p> : null}
      {posts.isError ? (
        <p className="text-sm">{posts.error.message}</p>
      ) : null}
      {posts.data ? (
        <>
          <table className="w-full text-left text-sm">
            <thead className="text-muted-foreground">
              <tr className="border-b">
                <th className="py-2 pr-4 font-medium">Title</th>
                <th className="py-2 pr-4 font-medium">Slug</th>
                <th className="py-2 font-medium">Tags</th>
              </tr>
            </thead>
            <tbody>
              {posts.data.data.map((post) => (
                <tr key={post.id} className="border-b">
                  <td className="py-2 pr-4">
                    <a className="underline-offset-4 hover:underline" href={postHref(post.id)}>
                      {post.title}
                    </a>
                  </td>
                  <td className="py-2 pr-4 text-muted-foreground">{post.slug}</td>
                  <td className="py-2">
                    {post.tags.map((tag) => tag.name).join(", ")}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          <Pager
            page={posts.data.current_page}
            lastPage={posts.data.last_page}
            total={posts.data.total}
            onPageChange={onPageChange}
          />
        </>
      ) : null}
    </section>
  );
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
