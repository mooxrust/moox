import {
  isRecord,
  readJson,
  readNullableString,
  readNumber,
  readString,
} from "./json";
import { parseTag, type Tag } from "./tags";

export type Post = {
  id: number;
  title: string;
  slug: string;
  body: string;
  published_at: string | null;
  tags: Tag[];
};

export type PostPage = {
  data: Post[];
  current_page: number;
  last_page: number;
  total: number;
};

export function parsePost(value: unknown): Post {
  if (!isRecord(value)) {
    throw new Error("Expected post object");
  }
  const tagsValue = value.tags;
  if (!Array.isArray(tagsValue)) {
    throw new Error("Expected post tags");
  }
  return {
    id: readNumber(value, "id"),
    title: readString(value, "title"),
    slug: readString(value, "slug"),
    body: readString(value, "body"),
    published_at: readNullableString(value, "published_at"),
    tags: tagsValue.map(parseTag),
  };
}

export function parsePostPage(value: unknown): PostPage {
  if (!isRecord(value) || !Array.isArray(value.data)) {
    throw new Error("Expected post page");
  }
  return {
    data: value.data.map(parsePost),
    current_page: readNumber(value, "current_page"),
    last_page: readNumber(value, "last_page"),
    total: readNumber(value, "total"),
  };
}

export async function fetchPosts(page: number): Promise<PostPage> {
  const path = `/api/posts?page=${page}`;
  return parsePostPage(await readJson(await fetch(path), path));
}

export async function fetchPost(id: string): Promise<Post> {
  const path = `/api/posts/${id}`;
  return parsePost(await readJson(await fetch(path), path));
}
