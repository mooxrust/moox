import { getApiAdminV1TestTags, getApiAdminV1TestTagsId } from "./generated/client";
import type { GetApiAdminV1TestTags200 } from "./generated/models/getApiAdminV1TestTags200";
import type { GetApiAdminV1TestTags200DataItem } from "./generated/models/getApiAdminV1TestTags200DataItem";
import type { GetApiAdminV1TestTagsId200Data } from "./generated/models/getApiAdminV1TestTagsId200Data";
import { RequestError } from "./request";

export type Tag = GetApiAdminV1TestTags200DataItem;
export type TagDetail = GetApiAdminV1TestTagsId200Data;
export type TagPage = GetApiAdminV1TestTags200;

const session: RequestInit = {
  credentials: "include",
  headers: { Accept: "application/json" },
};

export async function fetchTags(page: number): Promise<TagPage> {
  const response = await getApiAdminV1TestTags({ page }, session);
  if (response.status !== 200) {
    throw new RequestError("/api/admin/v1/test/tags", response.status);
  }
  return response.data;
}

export async function fetchTag(id: string): Promise<TagDetail> {
  const response = await getApiAdminV1TestTagsId(Number(id), { include: "posts" }, session);
  if (response.status !== 200) {
    throw new RequestError(`/api/admin/v1/test/tags/${id}`, response.status);
  }
  return response.data.data;
}
