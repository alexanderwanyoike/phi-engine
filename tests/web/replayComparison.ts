import type { GameState } from './replayRecording';

/**
 * The largest differences that the replay permits between the desktop and a browser. These are
 * the limits that the Browser games design proposes, and the owner decides them. Lamps lit, the
 * night number and the phase must be equal.
 */
export const LIMITS = { position: 0.01, oil: 0.01, light: 0.01 } as const;

export type Measured = keyof typeof LIMITS;

/** One value of one update, on the desktop and in the browser. */
export interface Difference {
  update: number;
  value: string;
  desktop: number | string | undefined;
  browser: number | string | undefined;
  size: number;
}

export interface Comparison {
  /** The number of values that the comparison checked. */
  compared: number;
  /** The largest difference of each measured kind of value. */
  worst: Record<Measured, Difference | null>;
  /** The values that must be equal and are not, in update order. */
  unequal: Difference[];
}

const PHASES: [string, string][] = [
  ['Night ', 'play'],
  ['Dawn', 'dawn'],
  ['The lantern went out', 'lost'],
  ['You kept the light', 'won'],
];

/**
 * The Lampwarden values in a state. The status display shows the oil, then one block for each
 * lamp, then one block for each night, and a full block is a lit lamp or a night that started.
 */
const lampwarden = ({ bars, status }: GameState) => ({
  oil: bars.at(0),
  lampsLit: bars.slice(1, 6).filter((fill) => fill === 1).length,
  night: bars.slice(6).filter((fill) => fill === 1).length,
  phase: PHASES.find(([start]) => status.startsWith(start))?.[1] ?? status,
});

/** Compares the state of each update in the browser with the desktop state. */
export const compareReplay = (desktop: GameState[], browser: GameState[]): Comparison => {
  const comparison: Comparison = {
    compared: 0,
    worst: { position: null, oil: null, light: null },
    unequal: [],
  };
  const measure = (kind: Measured, difference: Omit<Difference, 'size'>) => {
    comparison.compared += 1;
    const { desktop: a, browser: b } = difference;
    if (typeof a !== 'number' || typeof b !== 'number') {
      if (a !== b) {
        comparison.unequal.push({ ...difference, size: Infinity });
      }
      return;
    }
    const size = Math.abs(a - b);
    const worst = comparison.worst[kind];
    // A NaN size is not less than or equal, so it becomes the worst.
    if (!worst || !(size <= worst.size)) {
      comparison.worst[kind] = { ...difference, size };
    }
  };
  const requireEqual = (difference: Omit<Difference, 'size'>) => {
    comparison.compared += 1;
    if (difference.desktop !== difference.browser) {
      comparison.unequal.push({ ...difference, size: Infinity });
    }
  };

  desktop.forEach((expected, update) => {
    const played = browser.at(update);
    if (!played) {
      requireEqual({ update, value: 'update', desktop: 'played', browser: undefined });
      return;
    }
    Object.entries(expected.positions).forEach(([name, position]) => {
      position.forEach((coordinate, axis) => {
        measure('position', {
          update,
          value: `${name} ${'xyz'[axis]}`,
          desktop: coordinate,
          browser: played.positions[name]?.[axis],
        });
      });
    });
    (['positions', 'lights'] as const).forEach((values) => {
      Object.keys(played[values])
        .filter((name) => !(name in expected[values]))
        .forEach((name) => {
          requireEqual({
            update,
            value: `${name} ${values}`,
            desktop: undefined,
            browser: 'there',
          });
        });
    });
    Object.entries(expected.lights).forEach(([name, light]) => {
      measure('light', {
        update,
        value: `${name} light`,
        desktop: light,
        browser: played.lights[name],
      });
    });
    const a = lampwarden(expected);
    const b = lampwarden(played);
    measure('oil', { update, value: 'oil', desktop: a.oil, browser: b.oil });
    requireEqual({ update, value: 'lamps lit', desktop: a.lampsLit, browser: b.lampsLit });
    requireEqual({ update, value: 'night', desktop: a.night, browser: b.night });
    requireEqual({ update, value: 'phase', desktop: a.phase, browser: b.phase });
  });
  if (browser.length > desktop.length) {
    requireEqual({
      update: desktop.length,
      value: 'update',
      desktop: undefined,
      browser: 'played',
    });
  }
  return comparison;
};

/** The difference as text for a test message. */
export const describeDifference = (difference: Difference | null): string =>
  difference
    ? `${difference.value} at update ${difference.update}: desktop ${difference.desktop}, browser ${difference.browser}, difference ${difference.size}`
    : 'none';
