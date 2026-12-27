import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentProps } from "react";

import { cn } from "../../lib/utils";

const toastVariants = cva(
  "rounded-lg border px-3 py-2 text-sm shadow-sm",
  {
    variants: {
      variant: {
        default: "border-border bg-card text-card-foreground",
        success: "border-success/30 bg-success/10 text-foreground",
        warning: "border-warning/30 bg-warning/10 text-foreground",
        destructive: "border-destructive/30 bg-destructive/10 text-destructive",
      },
    },
    defaultVariants: {
      variant: "default",
    },
  },
);

function Toast({
  className,
  variant = "default",
  ...props
}: ComponentProps<"div"> & VariantProps<typeof toastVariants>) {
  return (
    <div
      role="status"
      data-slot="toast"
      className={cn(toastVariants({ variant, className }))}
      {...props}
    />
  );
}

export { Toast, toastVariants };
