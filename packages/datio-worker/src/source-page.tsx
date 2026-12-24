import { useQuery } from "@tanstack/react-query";

import { fetchSource } from "./api";
import { formatCount, formatEta, formatPercent, modeLabel } from "./format";

export function SourcePage({ sourceKey }: { sourceKey: string }) {
  const source = useQuery({
    queryKey: ["source", sourceKey],
    queryFn: () => fetchSource(sourceKey),
    refetchInterval: 30_000,
  });

  if (source.isPending) {
    return <p>Loading source…</p>;
  }
  if (source.isError) {
    return <p>{source.error.message}</p>;
  }
  if (!source.data) {
    return <p>Source not found.</p>;
  }

  return (
    <section className="flex flex-col gap-4">
      <div>
        <h1 className="text-xl font-semibold">{source.data.name}</h1>
        <p className="text-sm text-muted-foreground">
          {source.data.host} · {modeLabel(source.data.mode)} ·{" "}
          {source.data.mode === "unavailable" ? "—" : formatPercent(source.data.progress)} · {formatEta(source.data.eta_seconds)}
        </p>
      </div>
      <ul className="flex flex-col gap-2">
        {source.data.completeness.map((item) => (
          <li key={item.name} className="text-sm">
            {item.name}: {formatCount(item.count)} / {formatCount(item.total)}
          </li>
        ))}
      </ul>
    </section>
  );
}
