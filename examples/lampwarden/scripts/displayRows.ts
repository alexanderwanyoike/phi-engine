import { Display, type DisplayMode, type DisplayPatch, type WindowMode } from 'phi-engine/settings';
import { Button, Choice, type Element } from 'phi-engine/ui';

type Apply = (patch: DisplayPatch) => void;

const WINDOW_LABELS: Record<WindowMode, string> = {
  windowed: 'Windowed',
  borderless: 'Borderless',
  fullscreen: 'Fullscreen',
};

/** A virtual screen can have a refresh rate of 0, which means that nobody knows it. */
function modeLabel({ width, height, refreshRate }: DisplayMode): string {
  const size = `${width} x ${height}`;
  return refreshRate === 0 ? size : `${size} at ${refreshRate} Hz`;
}

function windowRow(apply: Apply): Element {
  const { current, supports } = Display;
  const modes = supports.windowModes;
  return new Choice(
    'Window',
    modes.map((mode) => WINDOW_LABELS[mode]),
    (index) => apply({ windowMode: modes[index] }),
    { selected: Math.max(0, modes.indexOf(current.windowMode)) },
  );
}

function monitorRows(apply: Apply): readonly Element[] {
  const { current, monitors, supports, windowMonitor } = Display;
  if (!supports.monitors || monitors.length < 2) return [];
  // The system does not always give the monitor of the window. Then the primary one is shown.
  const shown = current.monitor ?? windowMonitor;
  const selected = monitors.findIndex(({ id, primary }) =>
    shown === null ? primary : id === shown,
  );
  return [
    new Choice(
      'Monitor',
      monitors.map(({ width, height }, index) => `Monitor ${index + 1} (${width} x ${height})`),
      (index) => apply({ monitor: monitors[index].id }),
      { selected: Math.max(0, selected) },
    ),
  ];
}

function resolutionRows(apply: Apply): readonly Element[] {
  const { current, modes, supports } = Display;
  if (!supports.modes) return [];
  const labels = modes.map(modeLabel);
  const selected = current.mode === null ? 0 : labels.indexOf(modeLabel(current.mode));
  // The choice only selects, so the player can go past a mode that does not work.
  const resolution = new Choice('Resolution', labels, () => {}, {
    selected: Math.max(0, selected),
  });
  return [
    resolution,
    new Button('Use this resolution', () => apply({ mode: modes[resolution.selected] })),
  ];
}

/** A row for each setting of the window that this computer or browser supports. */
export function displayRows(apply: Apply): readonly Element[] {
  return [windowRow(apply), ...monitorRows(apply), ...resolutionRows(apply)];
}
