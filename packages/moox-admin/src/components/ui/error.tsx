import type { ComponentProps } from "react";

import { cn } from "../../lib/utils";

function ErrorState({ className, ...props }: ComponentProps<"p">) {
  return (
    <p
      role="alert"
      data-slot="error"
      className={cn("text-sm text-destructive", className)}
      {...props}
    />
  );
}

export { ErrorState };
