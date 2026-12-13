export function clampPct(n: number): number {
  if (!Number.isFinite(n)) return 0;
  return Math.max(0, Math.min(100, n));
}

export function pct(n: number): string {
  return `${Math.round(clampPct(n))}%`;
}

export function planLabel(plan?: string | null): string {
  if (!plan || plan === "unknown") return "ChatGPT";
  const map: Record<string, string> = {
    free: "Free",
    plus: "Plus",
    pro: "Pro",
    business: "Business",
    team: "Team",
    enterprise: "Enterprise",
    edu: "Edu",
    education: "Edu",
  };
  return map[plan.toLowerCase()] ?? plan.charAt(0).toUpperCase() + plan.slice(1);
}

export function windowLabel(seconds: number): string {
  if (!seconds) return "Usage";
  if (seconds <= 60 * 60 * 6) return "Session";
  if (seconds <= 60 * 60 * 30) return "Daily";
  if (seconds <= 60 * 60 * 24 * 8) return "Weekly";
  return "Monthly";
}

export function toneFor(n: number): "mint" | "amber" | "red" {
  if (n >= 90) return "red";
  if (n >= 70) return "amber";
  return "mint";
}

export function resetIn(resetAt: number, now: number): string {
  if (!resetAt) return "No reset time";
  const s = resetAt - now;
  if (s <= 0) return "Resetting now";
  const d = Math.floor(s / 86400);
  const h = Math.floor((s % 86400) / 3600);
  const m = Math.floor((s % 3600) / 60);
  if (d > 0) return `${d}d ${h}h`;
  if (h > 0) return `${h}h ${m}m`;
  if (m > 0) return `${m}m ${s % 60}s`;
  return `${s}s`;
}

export function relative(ts: number, now: number): string {
  if (!ts) return "never";
  const s = Math.max(0, now - ts);
  if (s < 60) return "just now";
  if (s < 3600) return `${Math.floor(s / 60)}m ago`;
  if (s < 86400) return `${Math.floor(s / 3600)}h ago`;
  return `${Math.floor(s / 86400)}d ago`;
}

export function clock(ts: number): string {
  if (!ts) return "—";
  return new Date(ts * 1000).toLocaleTimeString([], {
    hour: "2-digit",
    minute: "2-digit",
  });
}

export function shortPath(p: string, max = 46): string {
  if (p.length <= max) return p;
  const parts = p.split(/[\\/]/);
  if (parts.length <= 2) return `…${p.slice(-max + 1)}`;
  return `${parts[0]}\\…\\${parts.slice(-2).join("\\")}`;
}

export function initials(label?: string | null): string {
  if (!label) return "?";
  const name = label.split("@")[0].replace(/[._-]+/g, " ").trim();
  const bits = name.split(/\s+/).filter(Boolean);
  if (bits.length >= 2) return (bits[0][0] + bits[1][0]).toUpperCase();
  return name.slice(0, 2).toUpperCase() || "?";
}

export function avatarClass(index: number): string {
  return `avatar avatar-${index % 6}`;
}

export function statusLabel(a: {
  needsLogin: boolean;
  usage: { primary: { usedPercent: number; resetAt: number } | null; secondary: { usedPercent: number; resetAt: number } | null; limitReached: boolean } | null;
}, now: number): { label: string; tone: "mint" | "amber" | "red" | "muted" } {
  if (a.needsLogin) return { label: "Sign in again", tone: "red" };
  if (!a.usage) return { label: "Waiting", tone: "muted" };
  const maxed = (w: { usedPercent: number; resetAt: number } | null) =>
    !!w && w.usedPercent >= 99.5 && (w.resetAt === 0 || w.resetAt > now);
  if (a.usage.limitReached || maxed(a.usage.primary) || maxed(a.usage.secondary)) {
    return { label: "At limit", tone: "red" };
  }
  const top = Math.max(
    a.usage.primary?.usedPercent ?? 0,
    a.usage.secondary?.usedPercent ?? 0,
  );
  if (top >= 80) return { label: "Almost full", tone: "amber" };
  return { label: "Ready", tone: "mint" };
}
