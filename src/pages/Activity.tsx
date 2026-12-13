import { useMemo, useState } from "react";
import {
  ArrowRightLeft,
  History,
  LogIn,
  TriangleAlert,
  Info,
} from "lucide-react";
import { useRelay, useNow } from "../lib/store";
import { Empty } from "../components/ui";
import { clock, relative } from "../lib/format";

const filters = [
  { id: "all", label: "All" },
  { id: "switch", label: "Switches" },
  { id: "limit", label: "Limits" },
  { id: "login", label: "Sign-ins" },
  { id: "error", label: "Errors" },
];

export function Activity() {
  const { snap } = useRelay();
  const now = useNow();
  const [filter, setFilter] = useState("all");
  if (!snap) return null;

  const rows = useMemo(
    () =>
      snap.activities.filter((a) => filter === "all" || a.kind === filter),
    [snap.activities, filter],
  );

  return (
    <div className="fade-in">
      <div className="page-head">
        <div>
          <h1 className="page-title">Activity</h1>
          <p className="page-sub">
            Every switch, limit and sign-in, kept on this PC.
          </p>
        </div>
        <div className="seg">
          {filters.map((f) => (
            <button
              key={f.id}
              className={filter === f.id ? "on" : ""}
              onClick={() => setFilter(f.id)}
            >
              {f.label}
            </button>
          ))}
        </div>
      </div>

      {rows.length === 0 ? (
        <Empty
          icon={<History size={22} />}
          title="Nothing here yet"
          body="Relay adds an entry when it switches accounts, sees a limit, or signs one in."
        />
      ) : (
        <div className="card px-4 py-2">
          {rows.map((a, idx) => {
            const Icon =
              a.kind === "switch"
                ? ArrowRightLeft
                : a.kind === "limit"
                  ? TriangleAlert
                  : a.kind === "login"
                    ? LogIn
                    : a.kind === "error"
                      ? TriangleAlert
                      : Info;
            const color =
              a.kind === "switch"
                ? "#5be7a9"
                : a.kind === "limit"
                  ? "#ffb35c"
                  : a.kind === "login"
                    ? "#7aa7ff"
                    : a.kind === "error"
                      ? "#ff8a8a"
                      : "#8b93a5";
            return (
              <div key={a.id} className="flex gap-3">
                <div className="relative flex flex-col items-center pt-3.5">
                  <div
                    className="w-[26px] h-[26px] rounded-full grid place-items-center border shrink-0"
                    style={{
                      color,
                      borderColor: color + "33",
                      background: color + "12",
                    }}
                  >
                    <Icon size={12} />
                  </div>
                  {idx !== rows.length - 1 && (
                    <div className="w-px flex-1 bg-[var(--color-line)] mt-1" />
                  )}
                </div>
                <div className="flex-1 min-w-0 py-3 border-b border-[var(--color-line)] last:border-0">
                  <div className="flex items-center justify-between gap-3">
                    <div className="text-[12.2px] font-medium truncate">
                      {a.title}
                    </div>
                    <div className="text-[10.5px] text-[var(--color-faint)] shrink-0 num">
                      {clock(a.ts)} · {relative(a.ts, now)}
                    </div>
                  </div>
                  {a.detail && (
                    <div className="text-[11.3px] text-[var(--color-muted)] mt-0.5 break-words">
                      {a.detail}
                    </div>
                  )}
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
