import { useQuery } from "@tanstack/react-query";

import { fetchQueues } from "./api";
import { formatCount } from "./format";

export function QueuesPage() {
  const queues = useQuery({
    queryKey: ["queues"],
    queryFn: fetchQueues,
    refetchInterval: 15_000,
  });

  if (queues.isPending) {
    return <p>Loading queues…</p>;
  }
  if (queues.isError) {
    return <p>{queues.error.message}</p>;
  }
  if (!queues.data) {
    return <p>No queue data.</p>;
  }

  return (
    <section className="grid gap-3 sm:grid-cols-3">
      <div className="rounded-xl bg-card p-4 ring-1 ring-foreground/10">
        <p className="text-xs text-muted-foreground">Waiting</p>
        <p className="mt-1 text-lg font-medium">{formatCount(queues.data.waiting)}</p>
      </div>
      <div className="rounded-xl bg-card p-4 ring-1 ring-foreground/10">
        <p className="text-xs text-muted-foreground">Running</p>
        <p className="mt-1 text-lg font-medium">{formatCount(queues.data.running)}</p>
      </div>
      <div className="rounded-xl bg-card p-4 ring-1 ring-foreground/10">
        <p className="text-xs text-muted-foreground">Failed</p>
        <p className="mt-1 text-lg font-medium">{formatCount(queues.data.failed)}</p>
      </div>
    </section>
  );
}
