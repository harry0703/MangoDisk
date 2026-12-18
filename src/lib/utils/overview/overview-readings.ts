import type { ResourceReadings } from '@/lib/models/system-resources/system-resources';
import { cachedMetricValue } from '@/lib/utils/system-resources/metric-reading';
import { currentCpuTemperature } from '@/lib/utils/system-resources/cpu-temperature';

export interface OverviewReadings {
  cpuPercent: number | null;
  memoryPercent: number | null;
  gpuPercent: number | null;
  cpuTemperatureCelsius: number | null;
  networkName: string | null;
  uploadBytesPerSecond: number | null;
  downloadBytesPerSecond: number | null;
  diskReadBytesPerSecond: number | null;
  diskWriteBytesPerSecond: number | null;
}

/** Everything is `null` when unavailable; a missing reading is never shown as zero. */
export function overviewReadings(reading: ResourceReadings | null): OverviewReadings {
  if (!reading) {
    return {
      cpuPercent: null,
      memoryPercent: null,
      gpuPercent: null,
      cpuTemperatureCelsius: null,
      networkName: null,
      uploadBytesPerSecond: null,
      downloadBytesPerSecond: null,
      diskReadBytesPerSecond: null,
      diskWriteBytesPerSecond: null,
    };
  }
  const now = reading.observedAtMs;
  const network = cachedMetricValue(reading.network, now);
  const diskIo = cachedMetricValue(reading.diskIo, now);
  return {
    cpuPercent: cachedMetricValue(reading.cpu, now)?.usedPercent ?? null,
    memoryPercent: cachedMetricValue(reading.memory, now)?.memory.usedPercent ?? null,
    gpuPercent: cachedMetricValue(reading.gpu, now)?.usedPercent ?? null,
    cpuTemperatureCelsius: currentCpuTemperature(reading.cpuTemperature, now)?.celsius ?? null,
    networkName: network?.interface.name ?? null,
    uploadBytesPerSecond: network?.transmittedBytesPerSecond ?? null,
    downloadBytesPerSecond: network?.receivedBytesPerSecond ?? null,
    diskReadBytesPerSecond: diskIo?.readBytesPerSecond ?? null,
    diskWriteBytesPerSecond: diskIo?.writtenBytesPerSecond ?? null,
  };
}

/** Prefers the sampled adapter, then the first catalogued one. */
export function gpuName(reading: ResourceReadings | null): string | null {
  if (!reading) return null;
  return reading.gpu.value?.adapterName ?? reading.gpuAdapters[0]?.name ?? null;
}
