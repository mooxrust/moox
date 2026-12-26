import { getApiAdminV1Ui } from "./generated/client";
import type { getApiAdminV1UiResponse200 } from "./generated/client";

export type UiSpecification = getApiAdminV1UiResponse200["data"];

const session: RequestInit = {
  credentials: "include",
  headers: { Accept: "application/json" },
};

export async function fetchUiSpecification(): Promise<UiSpecification> {
  const response = await getApiAdminV1Ui(session);
  if (response.status !== 200) {
    throw new Error(`GET /api/admin/v1/ui failed with ${response.status}`);
  }
  return response.data;
}
