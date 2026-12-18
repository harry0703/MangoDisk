export interface BarGeometry {
  /** Left edge and width as a percentage of the plot width. */
  x: number;
  width: number;
  /** Height as a percentage of the plot height. */
  height: number;
}

export interface LineGeometry {
  /** SVG path data in a 100x100 viewBox where y grows downwards. */
  line: string;
  area: string;
  /** The same points in percent of the plot, used for hover targets. */
  points: { x: number; y: number }[];
}

/** Gridlines at 0, the middle and the top of the scale. */
export function axisTicks(max: number): number[] {
  return [0, max / 2, max];
}

/** One bar per slot; a slot's bar is centred in its share of the plot width. */
export function barGeometry(values: readonly number[], max: number): BarGeometry[] {
  if (!values.length || max <= 0) return values.map((_, index) => ({ x: index, width: 0, height: 0 }));
  const slot = 100 / values.length;
  const width = Math.min(slot * 0.55, 2.4);
  return values.map((value, index) => ({
    x: index * slot + (slot - width) / 2,
    width,
    height: Math.max(0, Math.min(100, (value / max) * 100)),
  }));
}

/** Plots (time, value) pairs between two instants against a 0..max scale. */
export function lineGeometry(
  points: readonly { atMs: number; value: number }[],
  startMs: number,
  endMs: number,
  max: number
): LineGeometry {
  const span = Math.max(1, endMs - startMs);
  const scaled = points.map(point => ({
    x: Math.max(0, Math.min(100, ((point.atMs - startMs) / span) * 100)),
    y: 100 - Math.max(0, Math.min(100, max > 0 ? (point.value / max) * 100 : 0)),
  }));
  const format = (value: number) => Number(value.toFixed(2));
  const line = scaled.map((point, index) => `${index ? 'L' : 'M'}${format(point.x)} ${format(point.y)}`).join(' ');
  const first = scaled[0];
  const last = scaled[scaled.length - 1];
  return {
    line,
    area: first && last ? `${line} L${format(last.x)} 100 L${format(first.x)} 100 Z` : '',
    points: scaled,
  };
}

/** Index of the entry whose x position (percent) is nearest to the pointer. */
export function nearestIndex(positions: readonly number[], pointerPercent: number): number {
  let best = -1;
  let distance = Infinity;
  positions.forEach((position, index) => {
    const delta = Math.abs(position - pointerPercent);
    if (delta < distance) {
      distance = delta;
      best = index;
    }
  });
  return best;
}
