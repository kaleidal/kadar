export function duration(seconds: number): string {
  const total = Math.max(0, Math.floor(seconds));
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor(total / 60) % 60;
  const rest = String(total % 60).padStart(2, "0");
  if (hours === 0) return `${minutes}:${rest}`;
  return `${hours}:${String(minutes).padStart(2, "0")}:${rest}`;
}

const CLOCK = new Intl.DateTimeFormat(undefined, { hour: "numeric", minute: "2-digit" });
const WEEKDAY = new Intl.DateTimeFormat(undefined, { weekday: "long" });
const MONTH = new Intl.DateTimeFormat(undefined, { month: "long", year: "numeric" });

function midnight(value: Date) {
  return new Date(value.getFullYear(), value.getMonth(), value.getDate()).getTime();
}

function daysAgo(date: Date, now: Date) {
  return Math.round((midnight(now) - midnight(date)) / 86_400_000);
}

export function clock(milliseconds: number): string {
  return CLOCK.format(milliseconds);
}

export function day(milliseconds: number, now = new Date()): string {
  const date = new Date(milliseconds);
  const days = daysAgo(date, now);
  if (days === 0) return "Today";
  if (days === 1) return "Yesterday";
  return new Intl.DateTimeFormat(undefined, {
    weekday: days < 7 ? "long" : undefined,
    day: "numeric",
    month: "long",
    year: date.getFullYear() === now.getFullYear() ? undefined : "numeric",
  }).format(date);
}

export function size(bytes: number): string {
  const units = ["B", "KB", "MB", "GB", "TB"];
  let value = bytes;
  let unit = 0;
  while (value >= 1000 && unit < units.length - 1) {
    value /= 1000;
    unit += 1;
  }
  return `${value >= 100 || unit === 0 ? Math.round(value) : value.toFixed(1).replace(/\.0$/, "")} ${units[unit]}`;
}

export function timecode(seconds: number): string {
  const tenths = Math.floor(Math.max(0, seconds) * 10) % 10;
  return `${duration(seconds)}.${tenths}`;
}

export function period(milliseconds: number, now = new Date()): string {
  const date = new Date(milliseconds);
  return daysAgo(date, now) < 7 ? "This week" : MONTH.format(date);
}

export function when(milliseconds: number, now = new Date()): string {
  const date = new Date(milliseconds);
  const days = daysAgo(date, now);
  if (days === 0) return clock(milliseconds);
  if (days === 1) return "Yesterday";
  if (days < 7) return WEEKDAY.format(date);
  return new Intl.DateTimeFormat(undefined, {
    month: "short",
    day: "numeric",
    year: date.getFullYear() === now.getFullYear() ? undefined : "numeric",
  }).format(date);
}
