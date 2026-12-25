import { expect, test } from "vite-plus/test";
import { parseTag } from "./src/tags";

test("tags require a numeric ID", () => {
  const tag = { id: 1, name: "Rust", slug: "rust" };
  expect(parseTag(tag)).toEqual(tag);
  expect(() => parseTag({ ...tag, id: "1" })).toThrow();
});
