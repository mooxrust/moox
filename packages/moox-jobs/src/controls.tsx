import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState, type ReactNode } from "react";
import { execute, type Action, type Snapshot } from "./api";
import { formatCount, quantity } from "./format";
import { Dashboard, Icon, Modal } from "./ui";

function describe(action: Action) {
  switch (action.kind) {
    case "retry":
      return { title: "Retry 1 job", detail: `${action.job.name} · ${action.job.job_id}` };
    case "group":
      return {
        title: `Retry ${quantity(action.group.count, "job")}`,
        detail: `All open failures in ${action.group.connection} / ${action.group.queue} for ${action.group.name}: ${action.group.error}`,
      };
    case "retry-all":
      return {
        title: `Retry all ${quantity(action.count, "job")}`,
        detail: "All currently open failures across all queues will be requeued.",
      };
    case "forget":
      return { title: "Forget failure", detail: `Permanently delete the failure record for ${action.job.name} · ${action.job.job_id}.` };
    case "restart":
      return {
        title: "Request restart",
        detail: "Workers finish the current job and then exit. Supervised workers such as moox-jobs:work start again. Unsupervised queue:work processes stay stopped until they are started again.",
      };
    case "pause":
      return { title: action.queue ? "Pause queue" : "Pause all", detail: `Stop taking new work from ${action.queue ?? "all queues"}.` };
    case "continue":
      return {
        title: action.queue ? "Continue queue" : "Continue all",
        detail: action.queue ? `Resume processing on ${action.queue}.` : "Lift the global pause. Individually paused queues stay paused.",
      };
  }
}

export function Controls({ data, children }: { data: Snapshot; children: ReactNode }) {
  const client = useQueryClient();
  const [pending, setPending] = useState<Action | null>(null);
  const mutation = useMutation({
    mutationFn: execute,
    retry: false,
    onSettled: () => {
      void client.invalidateQueries({ queryKey: ["jobs"] });
    },
  });
  const action = pending?.kind === "retry-all"
    ? { ...pending, count: data.overview.failed }
    : pending?.kind === "group"
      ? { ...pending, group: data.groups.find((group) => group.id === pending.group.id) }
      : pending;
  const result = mutation.data;
  const partial = result && (result.failed > 0 || result.retried !== result.requested);
  const notice = mutation.isError ? mutation.error.message
    : mutation.isPending ? "Sending request…"
    : result ? `${formatCount(result.retried)} of ${formatCount(result.requested)} retried · ${formatCount(result.failed)} failed`
    : mutation.isSuccess ? `${describe(mutation.variables).title} request accepted.` : null;
  const changed = action?.kind === "group"
    ? !action.group || pending?.kind !== "group" || action.group.count !== pending.group.count
    : action?.kind === "retry-all" && pending?.kind === "retry-all" && pending.count !== action.count;

  function close() {
    setPending(null);
  }

  return (
    <Dashboard.Provider value={{ data, act: setPending, busy: mutation.isPending || !data.overview.implemented }}>
      {children}
      {notice && (
        <div role="status" className={`notice toast ${mutation.isError || partial ? "bad" : "off"}`}>
          {notice}
          {!mutation.isPending && (
            <button className="icon-btn" aria-label="Dismiss" onClick={() => mutation.reset()}><Icon name="close" /></button>
          )}
        </div>
      )}
      {pending && (
        <Modal title={`${describe(pending).title}?`} close={close}>
          <p>{describe(pending).detail}</p>
          {changed && <p role="alert">The number of failures changed. Close and review the current jobs before retrying.</p>}
          <footer className="actions">
            <button className="btn" onClick={close}>Cancel</button>
            <button className="btn primary" disabled={changed || mutation.isPending || !data.overview.implemented}
              onClick={() => { mutation.mutate(pending); close(); }}>
              {describe(pending).title}
            </button>
          </footer>
        </Modal>
      )}
    </Dashboard.Provider>
  );
}
