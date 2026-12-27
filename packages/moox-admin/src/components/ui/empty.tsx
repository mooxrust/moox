import type { ComponentProps } from "react";

import { cn } from "../../lib/utils";

function Empty({ className, ...props }: ComponentProps<"p">) {
  return (
    <p
      data-slot="empty"
      className={cn("text-sm text-muted-foreground", className)}
      {...props}
    />
  );
}

export { Empty };
