import { createContext, useContext, useEffect, useId, useRef, type ReactNode } from "react";
import type { Action, Snapshot } from "./api";

const icons = {
  overview: "M4 4h6v6H4z M14 4h6v6h-6z M4 14h6v6H4z M14 14h6v6h-6z",
  queues: "M3 5h18M3 10h18M3 15h18M3 20h18",
  jobs: "M4 7h16a1 1 0 0 1 1 1v12H3V8a1 1 0 0 1 1-1ZM9 7V4h6v3M3 12h18M10 12v2h4v-2",
  failures: "M12 3 22 20H2ZM12 9v4M12 16v.2",
  workers: "M5 5h14v14H5zM9 9h6v6H9zM9 2v3M15 2v3M9 19v3M15 19v3M2 9h3M19 9h3M2 15h3M19 15h3",
  classes: "m2 7 10-5 10 5-10 5zM2 12l10 5 10-5M2 17l10 5 10-5",
  health: "M2 12h5l3-9 4 18 3-9h5",
  search: "M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0ZM15 15l6 6",
  moon: "M21 14a9 9 0 0 1-11-11A9 9 0 1 0 21 14Z",
  sun: "M17 12a5 5 0 1 1-10 0 5 5 0 1 1 10 0ZM12 1v2M12 21v2M1 12h2M21 12h2M4 4l2 2M18 18l2 2M4 20l2-2M18 6l2-2",
  pause: "M8 5v14M16 5v14",
  play: "M6 4 19 12 6 20z",
  retry: "M3 4v6h6M3 10a9 9 0 1 1 2 8",
  arrow: "M4 12h16m-6-6 6 6-6 6",
  close: "M6 6l12 12M6 18 18 6",
  settings: "M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6ZM19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9c.3.6.9 1 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1Z",
};

export function Icon({ name }: { name: keyof typeof icons }) {
  return (
    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor"
      strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d={icons[name]} />
    </svg>
  );
}

export const Dashboard = createContext<{
  data: Snapshot;
  act: (action: Action) => void;
  busy: boolean;
} | null>(null);

export function useDashboard() {
  const value = useContext(Dashboard);
  if (!value) throw new Error("Missing dashboard context.");
  return value;
}

export function Panel({ title, meta, tools, children, className = "" }: {
  title: string;
  meta?: ReactNode;
  tools?: ReactNode;
  children: ReactNode;
  className?: string;
}) {
  return (
    <section className={`panel ${className}`}>
      <div className="panel-frame">
        <header className="panel-head">
          <div className="panel-title"><h2>{title}</h2>{meta && <span>{meta}</span>}</div>
          {tools}
        </header>
        {children}
      </div>
    </section>
  );
}

export function Link({ href, children }: { href: string; children: ReactNode }) {
  return <a className="link" href={href}>{children}<Icon name="arrow" /></a>;
}

export function Badge({ tone, children }: { tone: "ok" | "warn" | "bad" | "off"; children: ReactNode }) {
  return <span className={`badge ${tone}`}>{children}</span>;
}

export function Empty({ children }: { children: ReactNode }) {
  return <p className="empty-state">{children}</p>;
}

export function RequestError({ error, retry, children }: { error: Error; retry: () => void; children?: ReactNode }) {
  return (
    <div className="notice bad" role="alert">
      <span>{error.message} {children}</span>
      <button className="btn" onClick={retry}>Try again</button>
    </div>
  );
}

export function Table<T>({ rows, rowKey, columns, empty }: {
  rows: T[];
  rowKey: (row: T, index: number) => string;
  columns: {
    label: string;
    cell: (row: T) => ReactNode;
    numeric?: boolean;
    show?: boolean;
  }[];
  empty: string;
}) {
  if (!rows.length) return <Empty>{empty}</Empty>;
  const visible = columns.filter((column) => column.show !== false);
  return (
    <div className="table-wrap">
      <table>
        <thead>
          <tr>{visible.map(({ label, numeric }) => (
            <th scope="col" className={numeric ? "num" : ""} key={label}>{label}</th>
          ))}</tr>
        </thead>
        <tbody>
          {rows.map((row, index) => (
            <tr key={rowKey(row, index)}>
              {visible.map(({ label, numeric, cell }) => (
                <td data-label={label} className={numeric ? "num" : ""} key={label}>{cell(row)}</td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

export function Pagination({ page, more, href }: {
  page: number;
  more: boolean;
  href: (page: number) => string;
}) {
  if (!more && page === 1) return null;
  return (
    <nav className="pager" aria-label="Pagination">
      {page > 1 && <a className="btn" href={href(page - 1)}>Previous</a>}
      Page {page}
      {more && <a className="btn" href={href(page + 1)}>Next</a>}
    </nav>
  );
}

export function Modal({ title, close, children }: {
  title: string;
  close: () => void;
  children: ReactNode;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  const id = useId();
  useEffect(() => {
    const dialog = ref.current;
    dialog?.showModal();
    return () => dialog?.close();
  }, []);
  return (
    <dialog ref={ref} aria-labelledby={id} onCancel={close}>
      <header className="panel-head">
        <h2 id={id}>{title}</h2>
        <button className="icon-btn" aria-label="Close" onClick={close}><Icon name="close" /></button>
      </header>
      <div className="dialog-body">{children}</div>
    </dialog>
  );
}
