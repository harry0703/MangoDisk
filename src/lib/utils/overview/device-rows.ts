import type { DeviceInformation } from '@/lib/models/overview/overview';

export type DeviceRowId = 'name' | 'model' | 'cpu' | 'memory' | 'gpu' | 'system' | 'uptime';

export interface DeviceRow {
  id: DeviceRowId;
  label: string;
  value: string | null;
}

/** Localized text supplied by the presentation layer, keeping this utility deterministic. */
export interface DeviceRowText {
  labels: Record<DeviceRowId, string>;
  cores: (count: number) => string;
  threads: (count: number) => string;
  memory: (bytes: number) => string;
  uptime: (seconds: number) => string;
}

const SEPARATOR = ' · ';

function join(parts: readonly (string | null | undefined)[]): string | null {
  const present = parts.filter((part): part is string => Boolean(part?.trim()));
  return present.length ? present.join(SEPARATOR) : null;
}

/** Rows keep their place when a fact is unavailable; `value` is then `null`. */
export function deviceRows(
  information: DeviceInformation | null,
  gpu: string | null,
  text: DeviceRowText
): DeviceRow[] {
  const info = information;
  const values: Record<DeviceRowId, string | null> = {
    name: info?.computerName ?? null,
    model: info?.model ?? info?.modelIdentifier ?? null,
    cpu: join([
      info?.cpuModel,
      info?.cpuPhysicalCores ? text.cores(info.cpuPhysicalCores) : null,
      info?.cpuLogicalCores ? text.threads(info.cpuLogicalCores) : null,
    ]),
    memory: info?.memoryTotalBytes ? text.memory(info.memoryTotalBytes) : null,
    gpu,
    system: info
      ? join([
          `${info.operatingSystem}${info.operatingSystemVersion ? ` ${info.operatingSystemVersion}` : ''}`,
          info.architecture,
        ])
      : null,
    uptime: info?.uptimeSeconds != null ? text.uptime(info.uptimeSeconds) : null,
  };
  return (Object.keys(values) as DeviceRowId[]).map(id => ({ id, label: text.labels[id], value: values[id] }));
}

/** Plain text for the clipboard; unavailable facts are omitted rather than copied as dashes. */
export function deviceRowsText(rows: readonly DeviceRow[]): string {
  return rows
    .filter(row => row.value)
    .map(row => `${row.label}: ${row.value}`)
    .join('\n');
}
