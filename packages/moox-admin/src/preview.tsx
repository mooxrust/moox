import { Badge } from "./components/ui/badge";
import { Button } from "./components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "./components/ui/card";
import { Checkbox } from "./components/ui/checkbox";
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogTitle,
} from "./components/ui/dialog";
import { Empty } from "./components/ui/empty";
import { ErrorState } from "./components/ui/error";
import { Input } from "./components/ui/input";
import { Loading } from "./components/ui/loading";
import { Menu, MenuContent, MenuItem, MenuTrigger } from "./components/ui/menu";
import { Select } from "./components/ui/select";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "./components/ui/table";
import { Toast } from "./components/ui/toast";

type PreviewQuery = {
  name: string;
  variant: string;
  state: string;
};

function readQuery(): PreviewQuery {
  const params = new URLSearchParams(window.location.search);
  return {
    name: params.get("name") ?? "",
    variant: params.get("variant") ?? "default",
    state: params.get("state") ?? "default",
  };
}

function buttonVariant(
  variant: string,
): "default" | "outline" | "secondary" | "ghost" | "destructive" | "link" {
  switch (variant) {
    case "outline":
    case "secondary":
    case "ghost":
    case "destructive":
    case "link":
      return variant;
    default:
      return "default";
  }
}

function badgeVariant(variant: string): "default" | "secondary" | "outline" | "destructive" {
  switch (variant) {
    case "secondary":
    case "outline":
    case "destructive":
      return variant;
    default:
      return "default";
  }
}

function toastVariant(variant: string): "default" | "success" | "warning" | "destructive" {
  switch (variant) {
    case "success":
    case "warning":
    case "destructive":
      return variant;
    default:
      return "default";
  }
}

export function Preview() {
  const query = readQuery();
  const disabled = query.state === "disabled";
  const focused = query.state === "focus";

  return (
    <div className="flex min-h-svh items-center justify-center bg-background p-6 text-foreground">
      {renderCell(query, disabled, focused)}
    </div>
  );
}

function renderCell(query: PreviewQuery, disabled: boolean, focused: boolean) {
  switch (query.name) {
    case "button":
      return (
        <Button
          variant={buttonVariant(query.variant)}
          disabled={disabled}
          autoFocus={focused}
          className={focused ? "preview-focus" : undefined}
        >
          Continue
        </Button>
      );
    case "input":
      return (
        <Input
          aria-label="Name"
          placeholder="Name"
          disabled={disabled}
          autoFocus={focused}
          className={focused ? "preview-focus w-64" : "w-64"}
        />
      );
    case "select":
      return (
        <Select
          aria-label="Status"
          defaultValue="draft"
          disabled={disabled}
          autoFocus={focused}
          className={focused ? "preview-focus" : undefined}
        >
          <option value="draft">Draft</option>
          <option value="published">Published</option>
        </Select>
      );
    case "checkbox":
      return (
        <label className="flex items-center gap-2 text-sm">
          <Checkbox
            defaultChecked
            disabled={disabled}
            autoFocus={focused}
            className={focused ? "preview-focus" : undefined}
          />
          Published
        </label>
      );
    case "badge":
      return <Badge variant={badgeVariant(query.variant)}>Draft</Badge>;
    case "card":
      return (
        <Card size={query.variant === "sm" ? "sm" : "default"} className="w-64">
          <CardHeader>
            <CardTitle>Post</CardTitle>
            <CardDescription>Shared card</CardDescription>
          </CardHeader>
          <CardContent>Hello</CardContent>
        </Card>
      );
    case "table":
      return (
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Title</TableHead>
              <TableHead>Status</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            <TableRow>
              <TableCell>Hello</TableCell>
              <TableCell>Draft</TableCell>
            </TableRow>
          </TableBody>
        </Table>
      );
    case "dialog":
      return (
        <Dialog defaultOpen>
          <DialogContent>
            <DialogTitle>Confirm</DialogTitle>
            <DialogDescription>Keyboard focus stays in the dialog.</DialogDescription>
            <DialogFooter>
              <DialogClose render={<Button />}>Close</DialogClose>
            </DialogFooter>
          </DialogContent>
        </Dialog>
      );
    case "menu":
      return (
        <Menu defaultOpen>
          <MenuTrigger render={<Button variant="outline" />}>Menu</MenuTrigger>
          <MenuContent>
            <MenuItem>Open</MenuItem>
            <MenuItem>Rename</MenuItem>
          </MenuContent>
        </Menu>
      );
    case "toast":
      return <Toast variant={toastVariant(query.variant)}>Saved.</Toast>;
    case "loading":
      return <Loading>Loading posts…</Loading>;
    case "empty":
      return <Empty>No posts yet.</Empty>;
    case "error":
      return <ErrorState>Could not load posts.</ErrorState>;
    default:
      return <p>Unknown component</p>;
  }
}
