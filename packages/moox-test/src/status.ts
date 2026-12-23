export type Status = {
  name: string;
  status: string;
};

export async function fetchStatus(): Promise<Status> {
  const response = await fetch("/api/status");
  if (!response.ok) {
    throw new Error(`GET /api/status failed with ${response.status}`);
  }
  return (await response.json()) as Status;
}
