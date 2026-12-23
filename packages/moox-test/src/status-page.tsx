import { useQuery } from "@tanstack/react-query";

import { fetchStatus } from "./status";

export function StatusPage() {
  const status = useQuery({
    queryKey: ["status"],
    queryFn: fetchStatus,
  });

  return (
    <section className="max-w-xl rounded-xl bg-card p-6 text-sm text-card-foreground ring-1 ring-foreground/10">
      <h1 className="text-base font-medium">Moox Test</h1>
      <p className="mt-1 text-muted-foreground">
        Generated app, crate REST API, and a TanStack Query admin page.
      </p>
      <div className="mt-6 flex flex-col gap-4">
        {status.isPending ? <p>Loading /api/status…</p> : null}
        {status.isError ? <p>{status.error.message}</p> : null}
        {status.data ? (
          <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2">
            <dt className="text-muted-foreground">name</dt>
            <dd>{status.data.name}</dd>
            <dt className="text-muted-foreground">status</dt>
            <dd>{status.data.status}</dd>
          </dl>
        ) : null}
        <button
          type="button"
          className="inline-flex h-8 w-fit items-center rounded-lg bg-primary px-2.5 text-sm font-medium text-primary-foreground"
          onClick={() => void status.refetch()}
        >
          Reload status
        </button>
      </div>
    </section>
  );
}
