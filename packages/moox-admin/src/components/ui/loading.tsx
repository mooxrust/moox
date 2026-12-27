import type { ComponentProps } from "react";

import { cn } from "../../lib/utils";

function Loading({ className, ...props }: ComponentProps<"p">) {
  return (
    <p
      role="status"
      data-slot="loading"
      className={cn("text-sm text-muted-foreground", className)}
      {...props}
    />
  );
}

export { Loading };
