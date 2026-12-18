const formatters = new Map<string, Intl.DateTimeFormat>();

function formatter(locale: string, withTime: boolean): Intl.DateTimeFormat {
  const key = `${locale}:${withTime}`;
  let value = formatters.get(key);
  if (!value) {
    value = new Intl.DateTimeFormat(locale, {
      day: 'numeric',
      month: 'short',
      ...(withTime ? { hour: '2-digit', minute: '2-digit', hourCycle: 'h23' } : {}),
    });
    formatters.set(key, value);
  }
  return value;
}

/** Short axis and tooltip label such as "18 Dec" or "18 Dec, 15:50". */
export function chartDateLabel(timestampMs: number, locale: string, withTime: boolean): string {
  return formatter(locale, withTime).format(new Date(timestampMs));
}
