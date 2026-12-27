import { useQuery } from "@tanstack/react-query";

import { requestErrorMessage, retryUnlessAuthError } from "./request";
import { fetchTag } from "./tags";

type TagPageProps = {
  tagId: string;
  tagsHref: string;
  postHref: (id: number) => string;
};

export function TagPage({ tagId, tagsHref, postHref }: TagPageProps) {
  const tag = useQuery({
    queryKey: ["tags", tagId],
    queryFn: () => fetchTag(tagId),
    retry: retryUnlessAuthError,
  });

  return (
    <section className="max-w-2xl">
      <a
        className="text-sm text-muted-foreground underline-offset-4 hover:underline"
        href={tagsHref}
      >
        Tags
      </a>
      {tag.isPending ? <p className="mt-4 text-sm">Loading tag…</p> : null}
      {tag.isError ? <p className="mt-4 text-sm">{requestErrorMessage(tag.error)}</p> : null}
      {tag.data ? (
        <div className="mt-4 flex flex-col gap-4">
          <div>
            <h1 className="text-base font-medium">{tag.data.name}</h1>
            <p className="mt-1 text-sm text-muted-foreground">{tag.data.slug}</p>
          </div>
          <ul className="flex flex-col gap-2 text-sm">
            {(tag.data.posts ?? []).map((post) => (
              <li key={post.id}>
                <a className="underline-offset-4 hover:underline" href={postHref(post.id)}>
                  {post.title}
                </a>
              </li>
            ))}
          </ul>
        </div>
      ) : null}
    </section>
  );
}
