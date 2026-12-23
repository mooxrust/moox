import { createFileRoute } from "@tanstack/react-router";

import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";

export const Route = createFileRoute("/about")({
  component: AboutPage,
});

function AboutPage() {
  return (
    <Card className="max-w-xl">
      <CardHeader>
        <CardTitle>Moox shell</CardTitle>
        <CardDescription>
          The web shell hosts admin packages. Laravel serves this SPA and the
          crate REST API.
        </CardDescription>
      </CardHeader>
      <CardContent>
        <p className="text-sm text-muted-foreground">
          Client routing stays in the browser. Reloading this path still returns
          the shell.
        </p>
      </CardContent>
    </Card>
  );
}
