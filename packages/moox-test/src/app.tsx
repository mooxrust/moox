import { useQuery } from "@tanstack/react-query";

import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { fetchStatus } from "@/status";

export function App() {
  const status = useQuery({
    queryKey: ["status"],
    queryFn: fetchStatus,
  });

  return (
    <main className="flex min-h-svh items-center justify-center p-6">
      <Card className="w-full max-w-md">
        <CardHeader>
          <CardTitle>Moox Test</CardTitle>
          <CardDescription>
            Generated app, crate REST API, and a TanStack Query frontend.
          </CardDescription>
        </CardHeader>
        <CardContent className="flex flex-col gap-4">
          {status.isPending ? <p>Loading /api/status…</p> : null}
          {status.isError ? <p>{status.error.message}</p> : null}
          {status.data ? (
            <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2 text-sm">
              <dt className="text-muted-foreground">name</dt>
              <dd>{status.data.name}</dd>
              <dt className="text-muted-foreground">status</dt>
              <dd>{status.data.status}</dd>
            </dl>
          ) : null}
          <Button type="button" onClick={() => void status.refetch()}>
            Reload status
          </Button>
        </CardContent>
      </Card>
    </main>
  );
}
