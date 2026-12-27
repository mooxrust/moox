import { getApiAdminV1TestPosts, getApiAdminV1TestPostsId } from "./generated/client";
import type { GetApiAdminV1TestPosts200 } from "./generated/models/getApiAdminV1TestPosts200";
import type { GetApiAdminV1TestPosts200DataItem } from "./generated/models/getApiAdminV1TestPosts200DataItem";
import type { GetApiAdminV1TestPostsId200Data } from "./generated/models/getApiAdminV1TestPostsId200Data";
import { RequestError } from "./request";

export type Post = GetApiAdminV1TestPosts200DataItem;
export type PostDetail = GetApiAdminV1TestPostsId200Data;
export type PostPage = GetApiAdminV1TestPosts200;

const session: RequestInit = {
  credentials: "include",
  headers: { Accept: "application/json" },
};

export async function fetchPosts(page: number): Promise<PostPage> {
  const response = await getApiAdminV1TestPosts({ page, include: "tags" }, session);
  if (response.status !== 200) {
    throw new RequestError("/api/admin/v1/test/posts", response.status);
  }
  return response.data;
}

export async function fetchPost(id: string): Promise<PostDetail> {
  const response = await getApiAdminV1TestPostsId(Number(id), { include: "tags" }, session);
  if (response.status !== 200) {
    throw new RequestError(`/api/admin/v1/test/posts/${id}`, response.status);
  }
  return response.data.data;
}
