import { expect, test } from "vite-plus/test";
import {
  getGetApiAdminV1TestPostsUrl,
  getGetApiAdminV1TestTagsUrl,
  getGetApiAdminV1UiUrl,
} from "./src/generated/client";

test("generated client uses the admin API paths", () => {
  expect(getGetApiAdminV1TestPostsUrl({ page: 2, include: "tags" })).toBe(
    "/api/admin/v1/test/posts?page=2&include=tags",
  );
  expect(getGetApiAdminV1TestPostsUrl({ "filter[title]": "News" })).toBe(
    "/api/admin/v1/test/posts?filter%5Btitle%5D=News",
  );
  expect(getGetApiAdminV1TestTagsUrl({ page: 1 })).toBe("/api/admin/v1/test/tags?page=1");
  expect(getGetApiAdminV1UiUrl()).toBe("/api/admin/v1/ui");
});
