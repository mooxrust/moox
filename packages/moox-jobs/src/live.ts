import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { decodeSnapshot, fetchSnapshot, type Snapshot } from "./api";

const key = ["jobs", "snapshot"];

function older(next: Snapshot, current: Snapshot) {
  return next.profile.verbosity === current.profile.verbosity
    && next.profile.density === current.profile.density
    && next.health.sampled_at < current.health.sampled_at;
}

export function useLiveSnapshot() {
  const client = useQueryClient();
  const [transport, setTransport] = useState<"Connecting" | "Live · SSE" | "Polling">("Connecting");
  const query = useQuery({
    queryKey: key,
    queryFn: async ({ signal }) => {
      const next = await fetchSnapshot(signal);
      const current = client.getQueryData<Snapshot>(key);
      if (current && older(next, current)) {
        return current;
      }
      return next;
    },
    retry: false,
    refetchInterval: transport === "Polling" ? 5_000 : false,
  });

  useEffect(() => {
    let stream: EventSource | undefined;
    let retry: number;
    let watchdog: number;

    function fallback() {
      stream?.close();
      stream = undefined;
      window.clearTimeout(watchdog);
      window.clearTimeout(retry);
      setTransport("Polling");
      void client.invalidateQueries({ queryKey: key });
      retry = window.setTimeout(connect, 10_000);
    }

    function connect() {
      if (typeof EventSource === "undefined") {
        setTransport("Polling");
        return;
      }
      const source = new EventSource("/api/jobs/stream");
      stream = source;
      watchdog = window.setTimeout(fallback, 10_000);
      source.onerror = () => {
        if (source === stream) fallback();
      };
      source.addEventListener("update", (event) => {
        if (source !== stream) return;
        try {
          const next = decodeSnapshot(JSON.parse(event.data));
          const current = client.getQueryData<Snapshot>(key);
          if (current && older(next, current)) {
            return;
          }
          void client.cancelQueries({ queryKey: key });
          client.setQueryData(key, next);
          setTransport("Live · SSE");
          window.clearTimeout(watchdog);
          watchdog = window.setTimeout(fallback, 10_000);
        } catch {
          fallback();
        }
      });
    }

    connect();
    return () => {
      stream?.close();
      stream = undefined;
      window.clearTimeout(watchdog);
      window.clearTimeout(retry);
    };
  }, [client]);

  return { query, transport };
}
