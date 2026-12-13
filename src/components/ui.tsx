import { useEffect, type ReactNode } from "react";
import {
  AlertTriangle,
  CheckCircle2,
  Info,
  Minus,
  Square,
  X,
  XCircle,
} from "lucide-react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  avatarClass,
  clampPct,
  initials,
  pct,
  resetIn,
  toneFor,
  windowLabel,
} from "../lib/format";
import { useRelay } from "../lib/store";
import type { Usage } from "../types";

export function LogoMark({ size = 18 }: { size?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      aria-hidden="true"
    >
      <path
        d="M20.2 9.2a8.2 8.2 0 1 0 .6 5.3"
        stroke="#5BE7A9"
        strokeWidth="2.6"
        strokeLinecap="round"
      />
      <circle cx="16.4" cy="3.6" r="1.9" fill="#FFB35C" />
    </svg>
  );
}

export function TitleBar() {
  const win = getCurrentWindow();
  return (
    <div className="titlebar">
      <div
        className="drag-region"
        data-tauri-drag-region
        onDoubleClick={() => win.toggleMaximize()}
      >
        <div
          className="logo-mark"
          data-tauri-drag-region
          style={{ width: 24, height: 24, borderRadius: 7, pointerEvents: "none" }}
        >
          <LogoMark size={15} />
        </div>
        <div className="logo-text" data-tauri-drag-region style={{ pointerEvents: "none" }}>
          Codex Relay <span>&nbsp;multi-account</span>
        </div>
      </div>
      <div className="win-controls">
        <button
          className="win-btn"
          title="Minimize"
          onClick={() => win.minimize()}
        >
          <Minus size={15} />
        </button>
        <button
          className="win-btn"
          title="Maximize"
          onClick={() => win.toggleMaximize()}
        >
          <Square size={11} />
        </button>
        <button
          className="win-btn close"
          title="Close to tray"
          onClick={() => win.close()}
        >
          <X size={15} />
        </button>
      </div>
    </div>
  );
}

export function Avatar({
  label,
  index,
  size = 38,
  ring = false,
}: {
  label?: string | null;
  index: number;
  size?: number;
  ring?: boolean;
}) {
  return (
    <div
      className={`${avatarClass(index)} ${ring ? "avatar-ring" : ""}`}
      style={{ width: size, height: size, fontSize: Math.round(size * 0.34) }}
      title={label ?? undefined}
    >
      {initials(label)}
    </div>
  );
}

export function Bar({
  value,
  className = "",
}: {
  value: number;
  className?: string;
}) {
  const tone = toneFor(value);
  return (
    <div className={`bar ${className}`}>
      <div
        className={`bar-fill bar-${tone}`}
        style={{ width: `${clampPct(value)}%` }}
      />
    </div>
  );
}

export function UsageMeter({
  label,
  usedPercent,
  resetAt,
  now,
  compact = false,
}: {
  label: string;
  usedPercent: number;
  resetAt: number;
  now: number;
  compact?: boolean;
}) {
  return (
    <div>
      <div className={`flex items-baseline justify-between ${compact ? "mb-1" : "mb-1.5"}`}>
        <span className="text-[11px] text-[var(--color-muted)]">{label}</span>
        <span className="num text-[11.5px] text-[var(--color-ink)]">
          {pct(usedPercent)}
          <span className="text-[var(--color-faint)]">
            {" "}· {resetAt > now ? `${resetIn(resetAt, now)}` : "reset"}
          </span>
        </span>
      </div>
      <Bar value={usedPercent} />
    </div>
  );
}

export function UsageRows({
  usage,
  now,
  compact = false,
}: {
  usage: Usage | null;
  now: number;
  compact?: boolean;
}) {
  if (!usage) {
    return (
      <div className="text-[11.5px] text-[var(--color-faint)]">
        Usage will appear after the first check.
      </div>
    );
  }
  const rows: ReactNode[] = [];
  if (usage.primary) {
    rows.push(
      <UsageMeter
        key="primary"
        label={windowLabel(usage.primary.windowSeconds)}
        usedPercent={usage.primary.usedPercent}
        resetAt={usage.primary.resetAt}
        now={now}
        compact={compact}
      />,
    );
  }
  if (usage.secondary) {
    rows.push(
      <UsageMeter
        key="secondary"
        label={windowLabel(usage.secondary.windowSeconds)}
        usedPercent={usage.secondary.usedPercent}
        resetAt={usage.secondary.resetAt}
        now={now}
        compact={compact}
      />,
    );
  }
  if (!rows.length) {
    rows.push(
      <div key="none" className="text-[11.5px] text-[var(--color-faint)]">
        No active usage window.
      </div>,
    );
  }
  return <div className="space-y-2.5">{rows}</div>;
}

export function UsageRing({
  value,
  size = 92,
  stroke = 8,
  children,
}: {
  value: number;
  size?: number;
  stroke?: number;
  children?: ReactNode;
}) {
  const r = (size - stroke) / 2;
  const c = 2 * Math.PI * r;
  const shown = clampPct(value);
  const tone = toneFor(shown);
  const color =
    tone === "red" ? "#ff6b6b" : tone === "amber" ? "#ffb35c" : "#5be7a9";
  return (
    <div className="relative" style={{ width: size, height: size }}>
      <svg width={size} height={size} className="-rotate-90">
        <circle
          cx={size / 2}
          cy={size / 2}
          r={r}
          className="ring-track"
          strokeWidth={stroke}
          fill="none"
        />
        <circle
          cx={size / 2}
          cy={size / 2}
          r={r}
          stroke={color}
          strokeWidth={stroke}
          fill="none"
          strokeLinecap="round"
          strokeDasharray={c}
          strokeDashoffset={c - (c * shown) / 100}
          style={{ transition: "stroke-dashoffset 600ms ease, stroke 300ms" }}
        />
      </svg>
      <div className="absolute inset-0 grid place-items-center">{children}</div>
    </div>
  );
}

export function Toggle({
  on,
  onChange,
  label,
}: {
  on: boolean;
  onChange: (v: boolean) => void;
  label?: string;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={on}
      aria-label={label}
      className={`switch ${on ? "on" : ""}`}
      onClick={() => onChange(!on)}
    />
  );
}

export function Chip({
  tone = "plain",
  children,
}: {
  tone?: "plain" | "mint" | "amber" | "red" | "blue";
  children: ReactNode;
}) {
  return <span className={`chip chip-${tone}`}>{children}</span>;
}

export function Modal({
  title,
  subtitle,
  children,
  footer,
  onClose,
  width = 460,
  closable = true,
}: {
  title: string;
  subtitle?: string;
  children: ReactNode;
  footer?: ReactNode;
  onClose: () => void;
  width?: number;
  closable?: boolean;
}) {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape" && closable) onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [closable, onClose]);
  return (
    <div
      className="overlay"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget && closable) onClose();
      }}
    >
      <div className="modal" style={{ width }}>
        <div className="modal-head">
          <div className="flex items-start justify-between gap-4">
            <div>
              <h2 className="text-[15.5px] font-semibold m-0">{title}</h2>
              {subtitle && (
                <p className="text-[12px] text-[var(--color-muted)] mt-1 mb-0 leading-relaxed">
                  {subtitle}
                </p>
              )}
            </div>
            {closable && (
              <button className="btn btn-ghost btn-icon" onClick={onClose}>
                <X size={15} />
              </button>
            )}
          </div>
        </div>
        <div className="modal-body">{children}</div>
        {footer && <div className="modal-foot">{footer}</div>}
      </div>
    </div>
  );
}

export function Toasts() {
  const { toasts, dismissToast } = useRelay();
  return (
    <div className="fixed bottom-5 right-5 z-[60] flex flex-col gap-2 items-end">
      {toasts.map((t) => {
        const Icon =
          t.kind === "success"
            ? CheckCircle2
            : t.kind === "error"
              ? XCircle
              : Info;
        const color =
          t.kind === "success"
            ? "#5be7a9"
            : t.kind === "error"
              ? "#ff8a8a"
              : "#9fb4ff";
        return (
          <div key={t.id} className="toast">
            <div className="flex items-start gap-2.5">
              <Icon size={16} style={{ color }} className="mt-0.5 shrink-0" />
              <div className="min-w-0 flex-1">
                <div className="text-[12.5px] font-medium leading-snug">
                  {t.title}
                </div>
                {t.detail && (
                  <div className="text-[11.5px] text-[var(--color-muted)] mt-0.5 whitespace-pre-wrap break-words">
                    {t.detail}
                  </div>
                )}
              </div>
              <button
                className="text-[var(--color-faint)] hover:text-[var(--color-ink)] shrink-0"
                onClick={() => dismissToast(t.id)}
              >
                <X size={13} />
              </button>
            </div>
          </div>
        );
      })}
    </div>
  );
}

export function Empty({
  icon,
  title,
  body,
  action,
}: {
  icon?: ReactNode;
  title: string;
  body: string;
  action?: ReactNode;
}) {
  return (
    <div className="empty">
      {icon && (
        <div className="mx-auto mb-2.5 text-[var(--color-mint)] grid place-items-center">
          {icon}
        </div>
      )}
      <div className="text-[13.5px] font-medium text-[var(--color-ink)]">
        {title}
      </div>
      <div className="text-[12px] mt-1 max-w-[380px] mx-auto leading-relaxed">
        {body}
      </div>
      {action && <div className="mt-4">{action}</div>}
    </div>
  );
}

export function Spinner({ size = 16 }: { size?: number }) {
  return (
    <svg
      className="spin"
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
    >
      <circle
        cx="12"
        cy="12"
        r="9"
        stroke="currentColor"
        strokeOpacity="0.2"
        strokeWidth="3"
      />
      <path
        d="M21 12a9 9 0 0 0-9-9"
        stroke="currentColor"
        strokeWidth="3"
        strokeLinecap="round"
      />
    </svg>
  );
}

export function SectionTitle({
  title,
  hint,
  right,
}: {
  title: string;
  hint?: string;
  right?: ReactNode;
}) {
  return (
    <div className="flex items-end justify-between gap-3 mb-3">
      <div>
        <h2 className="text-[13px] font-semibold m-0">{title}</h2>
        {hint && (
          <p className="text-[11.5px] text-[var(--color-faint)] m-0 mt-0.5">
            {hint}
          </p>
        )}
      </div>
      {right}
    </div>
  );
}

export function WarnIcon() {
  return <AlertTriangle size={16} />;
}
