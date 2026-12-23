import { isRecord, readJson, readNumber, readString } from "./json";

export type Tag = {
  id: number;
  name: string;
  slug: string;
};

export type TaggedPost = {
  id: number;
  title: string;
  slug: string;
};

export type TagDetail = Tag & {
  posts: TaggedPost[];
};

export type TagPage = {
  data: Tag[];
  current_page: number;
  last_page: number;
  total: number;
};

export function parseTag(value: unknown): Tag {
  if (!isRecord(value)) {
    throw new Error("Expected tag object");
  }
  return {
    id: readNumber(value, "id"),
    name: readString(value, "name"),
    slug: readString(value, "slug"),
  };
}

function parseTaggedPost(value: unknown): TaggedPost {
  if (!isRecord(value)) {
    throw new Error("Expected tagged post");
  }
  return {
    id: readNumber(value, "id"),
    title: readString(value, "title"),
    slug: readString(value, "slug"),
  };
}

export function parseTagDetail(value: unknown): TagDetail {
  const tag = parseTag(value);
  if (!isRecord(value) || !Array.isArray(value.posts)) {
    throw new Error("Expected tag posts");
  }
  return {
    ...tag,
    posts: value.posts.map(parseTaggedPost),
  };
}

export function parseTagPage(value: unknown): TagPage {
  if (!isRecord(value) || !Array.isArray(value.data)) {
    throw new Error("Expected tag page");
  }
  return {
    data: value.data.map(parseTag),
    current_page: readNumber(value, "current_page"),
    last_page: readNumber(value, "last_page"),
    total: readNumber(value, "total"),
  };
}

export async function fetchTags(page: number): Promise<TagPage> {
  const path = `/api/tags?page=${page}`;
  return parseTagPage(await readJson(await fetch(path), path));
}

export async function fetchTag(id: string): Promise<TagDetail> {
  const path = `/api/tags/${id}`;
  return parseTagDetail(await readJson(await fetch(path), path));
}
