import { getApiAdminV1Ui } from "./generated/client";
import type { getApiAdminV1UiResponse200 } from "./generated/client";
import { RequestError } from "./request";

export type UiSpecification = getApiAdminV1UiResponse200["data"];

export type ListUi = {
  title: string;
  description: string;
  columns: { field: string; label: string }[];
};

const session: RequestInit = {
  credentials: "include",
  headers: { Accept: "application/json" },
};

export async function fetchUiSpecification(): Promise<UiSpecification> {
  const response = await getApiAdminV1Ui(session);
  if (response.status !== 200) {
    throw new RequestError("/api/admin/v1/ui", response.status);
  }
  return response.data;
}

export function listUi(specification: UiSpecification, area: string, resource: string): ListUi {
  const match = specification.areas
    .find((item) => item.name === area)
    ?.resources.find((item) => item.name === resource);
  if (!match) {
    throw new Error(`UI specification is missing ${area}/${resource}`);
  }
  return {
    title: match.list.title,
    description: match.list.description,
    columns: match.list.columns,
  };
}
