import { useEffect, useState } from "react";

import { Badge } from "./components/ui/badge";
import { Button } from "./components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "./components/ui/card";
import { Checkbox } from "./components/ui/checkbox";
import {
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogTitle,
  DialogTrigger,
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

export function Overview() {
  const [dark, setDark] = useState(false);

  useEffect(() => {
    document.documentElement.classList.toggle("dark", dark);
    return () => {
      document.documentElement.classList.remove("dark");
    };
  }, [dark]);

  return (
    <div className="min-h-svh bg-background p-6 text-foreground">
      <div className="mx-auto flex max-w-4xl flex-col gap-6">
        <div className="flex items-center justify-between gap-4">
          <div>
            <h1 className="text-base font-medium">Moox admin components</h1>
            <p className="text-sm text-muted-foreground">
              First set with variants and states.
            </p>
          </div>
          <Button variant="outline" onClick={() => setDark((value) => !value)}>
            {dark ? "Light" : "Dark"}
          </Button>
        </div>
        <Card>
          <CardHeader>
            <CardTitle>Actions</CardTitle>
            <CardDescription>Buttons, badges and menu.</CardDescription>
          </CardHeader>
          <CardContent className="flex flex-wrap items-center gap-2">
            <Button>Default</Button>
            <Button variant="outline">Outline</Button>
            <Button variant="secondary">Secondary</Button>
            <Button variant="ghost">Ghost</Button>
            <Button variant="destructive">Destructive</Button>
            <Button variant="link">Link</Button>
            <Button disabled>Disabled</Button>
            <Badge>Default</Badge>
            <Badge variant="secondary">Secondary</Badge>
            <Badge variant="outline">Outline</Badge>
            <Badge variant="destructive">Destructive</Badge>
            <Menu>
              <MenuTrigger render={<Button variant="outline" />}>Menu</MenuTrigger>
              <MenuContent>
                <MenuItem>Open</MenuItem>
                <MenuItem>Rename</MenuItem>
              </MenuContent>
            </Menu>
          </CardContent>
        </Card>
        <Card>
          <CardHeader>
            <CardTitle>Fields</CardTitle>
          </CardHeader>
          <CardContent className="flex flex-col gap-3">
            <Input aria-label="Name" placeholder="Name" />
            <Select aria-label="Status" defaultValue="draft">
              <option value="draft">Draft</option>
              <option value="published">Published</option>
            </Select>
            <label className="flex items-center gap-2 text-sm">
              <Checkbox defaultChecked />
              Published
            </label>
          </CardContent>
        </Card>
        <Card>
          <CardHeader>
            <CardTitle>Table</CardTitle>
          </CardHeader>
          <CardContent>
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
          </CardContent>
        </Card>
        <div className="flex flex-wrap gap-2">
          <Dialog>
            <DialogTrigger render={<Button variant="outline" />}>Dialog</DialogTrigger>
            <DialogContent>
              <DialogTitle>Confirm</DialogTitle>
              <DialogDescription>Keyboard focus stays in the dialog.</DialogDescription>
              <DialogFooter>
                <DialogClose render={<Button />}>Close</DialogClose>
              </DialogFooter>
            </DialogContent>
          </Dialog>
        </div>
        <Toast>Saved.</Toast>
        <Toast variant="success">Published.</Toast>
        <Toast variant="warning">Check the slug.</Toast>
        <Toast variant="destructive">Could not save.</Toast>
        <Loading>Loading posts…</Loading>
        <Empty>No posts yet.</Empty>
        <ErrorState>Could not load posts.</ErrorState>
      </div>
    </div>
  );
}
