import { useQuery } from "@tanstack/react-query";

import { fetchPost } from "./posts";
import { requestErrorMessage, retryUnlessAuthError } from "./request";

type PostPageProps = {
  postId: string;
  postsHref: string;
  tagHref: (id: number) => string;
};

export function PostPage({ postId, postsHref, tagHref }: PostPageProps) {
  const post = useQuery({
    queryKey: ["posts", postId],
    queryFn: () => fetchPost(postId),
    retry: retryUnlessAuthError,
  });

  return (
    <section className="max-w-2xl">
      <a
        className="text-sm text-muted-foreground underline-offset-4 hover:underline"
        href={postsHref}
      >
        Posts
      </a>
      {post.isPending ? <p className="mt-4 text-sm">Loading post…</p> : null}
      {post.isError ? <p className="mt-4 text-sm">{requestErrorMessage(post.error)}</p> : null}
      {post.data ? (
        <article className="mt-4 flex flex-col gap-4">
          <div>
            <h1 className="text-base font-medium">{post.data.title}</h1>
            <p className="mt-1 text-sm text-muted-foreground">{post.data.slug}</p>
          </div>
          <p className="text-sm leading-6">{post.data.body}</p>
          <p className="text-sm">
            Tags:{" "}
            {(post.data.tags ?? []).map((tag, index) => (
              <span key={tag.id}>
                {index > 0 ? ", " : null}
                <a className="underline-offset-4 hover:underline" href={tagHref(tag.id)}>
                  {tag.name}
                </a>
              </span>
            ))}
          </p>
        </article>
      ) : null}
    </section>
  );
}
