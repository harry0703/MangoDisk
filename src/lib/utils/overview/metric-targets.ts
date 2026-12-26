import { PAGE_IDS } from '@/lib/models/shell/application-shell';
import type { OverviewMetricId, OverviewMetricTarget } from '@/lib/models/overview/overview';
import type { ResidentPanelPage } from '@/lib/models/resident/resident';
import { detailPage } from '@/lib/utils/resident/floating-metric';

/** The Linux tray panel only provides these tabs; other tabs would silently show the overview. */
const LINUX_PANEL_PAGES: ReadonlySet<ResidentPanelPage> = new Set(['overview', 'cpu', 'memory']);

/**
 * Chooses the detail screen for an overview metric. A tab the platform does not
 * provide resolves to `null`, which opens the panel on its default tab.
 */
export function metricTarget(metric: OverviewMetricId, platform: string): OverviewMetricTarget {
  if (metric === 'memory') return { kind: 'page', page: PAGE_IDS.memoryAnalysis };
  // Traffic has no single floating-metric id; either direction maps to the network tab.
  const page = detailPage(metric === 'network' ? 'download' : metric);
  return { kind: 'panel', page: platform === 'linux' && !LINUX_PANEL_PAGES.has(page) ? null : page };
}
