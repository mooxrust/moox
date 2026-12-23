import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createRootRoute, Link, Outlet } from "@tanstack/react-router";

const queryClient = new QueryClient();

export const Route = createRootRoute({
  component: RootLayout,
  notFoundComponent: NotFound,
});

function RootLayout() {
  return (
    <QueryClientProvider client={queryClient}>
      <div className="min-h-svh bg-background">
        <header className="border-b">
          <div className="mx-auto flex h-14 max-w-5xl items-center gap-6 px-6">
            <Link to="/" className="text-sm font-semibold">
              Moox
            </Link>
            <nav className="flex items-center gap-4 text-sm">
              <Link
                to="/"
                className="text-muted-foreground [&.active]:font-medium [&.active]:text-foreground"
              >
                Status
              </Link>
              <Link
                to="/posts"
                search={{ page: 1 }}
                className="text-muted-foreground [&.active]:font-medium [&.active]:text-foreground"
              >
                Posts
              </Link>
              <Link
                to="/tags"
                search={{ page: 1 }}
                className="text-muted-foreground [&.active]:font-medium [&.active]:text-foreground"
              >
                Tags
              </Link>
              <Link
                to="/about"
                className="text-muted-foreground [&.active]:font-medium [&.active]:text-foreground"
              >
                About
              </Link>
            </nav>
          </div>
        </header>
        <main className="mx-auto max-w-5xl p-6">
          <Outlet />
        </main>
      </div>
    </QueryClientProvider>
  );
}

function NotFound() {
  return <p className="text-sm text-muted-foreground">Page not found.</p>;
}
