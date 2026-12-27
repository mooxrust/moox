export class RequestError extends Error {
  readonly status: number;

  constructor(path: string, status: number) {
    super(`GET ${path} failed with ${status}`);
    this.name = "RequestError";
    this.status = status;
  }
}

export function requestErrorMessage(error: Error): string {
  if (error instanceof RequestError && (error.status === 401 || error.status === 403)) {
    return "Sign in to view this page.";
  }
  return error.message;
}

export function retryUnlessAuthError(failureCount: number, error: Error): boolean {
  if (error instanceof RequestError && (error.status === 401 || error.status === 403)) {
    return false;
  }
  return failureCount < 3;
}
