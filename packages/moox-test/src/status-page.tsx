import { useQuery } from "@tanstack/react-query";
import {
  Button,
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
  ErrorState,
  Loading,
} from "moox-admin";

import { fetchStatus } from "./status";

export function StatusPage() {
  const status = useQuery({
    queryKey: ["status"],
    queryFn: fetchStatus,
  });

  return (
    <Card className="max-w-xl">
      <CardHeader>
        <CardTitle>Moox Test</CardTitle>
        <CardDescription>
          Generated app, crate REST API, and a TanStack Query admin page.
        </CardDescription>
      </CardHeader>
      <CardContent className="flex flex-col gap-4">
        {status.isPending ? <Loading>Loading /api/status…</Loading> : null}
        {status.isError ? <ErrorState>{status.error.message}</ErrorState> : null}
        {status.data ? (
          <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-2">
            <dt className="text-muted-foreground">name</dt>
            <dd>{status.data.name}</dd>
            <dt className="text-muted-foreground">status</dt>
            <dd>{status.data.status}</dd>
          </dl>
        ) : null}
        <Button className="w-fit" onClick={() => void status.refetch()}>
          Reload status
        </Button>
      </CardContent>
    </Card>
  );
}
