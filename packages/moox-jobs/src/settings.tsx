import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { saveProfile, type Level, type Snapshot } from "./api";
import { Icon, Modal } from "./ui";

const verbosity: { value: Level; label: string; detail: string }[] = [
  { value: 1, label: "Essential", detail: "Workers, queues, failures, control" },
  { value: 2, label: "Standard", detail: "Flow, history, failure groups" },
  { value: 3, label: "Detailed", detail: "Runs, classes, percentiles, payloads" },
];

const density: { value: Level; label: string; detail: string }[] = [
  { value: 1, label: "Individual", detail: "Runs and failures first" },
  { value: 2, label: "Balanced", detail: "Rates, chart, last runs" },
  { value: 3, label: "Throughput", detail: "Flow, drain, classes, health" },
];

export function SettingsButton({ data }: { data: Snapshot }) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <button className="icon-btn" aria-label="Jobs settings" onClick={() => setOpen(true)}>
        <Icon name="settings" />
      </button>
      {open ? <SettingsDialog data={data} close={() => setOpen(false)} /> : null}
    </>
  );
}

function SettingsDialog({ data, close }: { data: Snapshot; close: () => void }) {
  const client = useQueryClient();
  const [pending, setPending] = useState<Level | null>(null);
  const mutation = useMutation({
    mutationFn: ({ verbosity, density }: { verbosity: Level; density: Level }) =>
      saveProfile(verbosity, density),
    onSuccess: (snapshot) => {
      client.setQueryData(["jobs", "snapshot"], snapshot);
      void client.invalidateQueries({ queryKey: ["jobs"] });
      setPending(null);
    },
  });
  const current = data.profile;

  function apply(verbosity: Level, density: Level) {
    mutation.mutate({ verbosity, density });
  }

  return (
    <>
      <Modal title="Jobs settings" close={close}>
        <div className="settings">
          <fieldset>
            <legend>Verbosity</legend>
            <p className="muted">Controls what workers collect. A change can drop metrics for jobs processed afterwards.</p>
            <div className="choice">
              {verbosity.map((item) => (
                <button
                  key={item.value}
                  type="button"
                  className={current.verbosity === item.value ? "on" : ""}
                  disabled={mutation.isPending}
                  onClick={() => {
                    if (item.value !== current.verbosity) setPending(item.value);
                  }}
                >
                  <strong>{item.label}</strong>
                  <span>{item.detail}</span>
                </button>
              ))}
            </div>
          </fieldset>
          <fieldset>
            <legend>Density</legend>
            <p className="muted">Changes the layout only. Collection stays the same.</p>
            <div className="choice">
              {density.map((item) => (
                <button
                  key={item.value}
                  type="button"
                  className={current.density === item.value ? "on" : ""}
                  disabled={mutation.isPending}
                  onClick={() => {
                    if (item.value !== current.density) apply(current.verbosity, item.value);
                  }}
                >
                  <strong>{item.label}</strong>
                  <span>{item.detail}</span>
                </button>
              ))}
            </div>
          </fieldset>
          {mutation.isError ? <p className="danger" role="alert">{mutation.error.message}</p> : null}
        </div>
      </Modal>
      {pending ? (
        <Modal title="Change verbosity?" close={() => setPending(null)}>
          <p>
            Verbosity will change from {label(verbosity, current.verbosity)} to {label(verbosity, pending)}.
            Workers will collect a different set of metrics from now on.
          </p>
          <p role="alert">
            Jobs processed at the new level will not get the metrics that level skips.
            Raising verbosity later cannot restore that gap.
          </p>
          <footer className="actions">
            <button className="btn" onClick={() => setPending(null)}>Cancel</button>
            <button
              className="btn primary"
              disabled={mutation.isPending}
              onClick={() => apply(pending, current.density)}
            >
              Change verbosity
            </button>
          </footer>
        </Modal>
      ) : null}
    </>
  );
}

function label(items: { value: Level; label: string }[], value: Level) {
  return items.find((item) => item.value === value)?.label ?? String(value);
}
