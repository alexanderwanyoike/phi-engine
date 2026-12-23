import type { DisplayChange } from '../settings/DisplayChange';
import type { DisplayMode } from '../settings/DisplayMode';
import type { DisplayMonitor } from '../settings/DisplayMonitor';
import type { DisplayPatch } from '../settings/DisplayPatch';
import type { DisplayService } from '../settings/DisplayService';
import type { DisplayState } from '../settings/DisplayState';
import type { DisplaySupport } from '../settings/DisplaySupport';
import { callDisplay } from './callDisplay';
import { checkOptions, checkRequiredOptions } from './checkOptions';
import type { DisplayCommandWire } from './DisplayCommandWire';
import type { DisplayWire } from './DisplayWire';
import { stepBus } from './StepBus';
import { stepError } from './stepError';

const VALUES: readonly (keyof DisplayPatch)[] = [
  'windowMode',
  'mode',
  'size',
  'monitor',
  'vsync',
  'frameLimit',
];

export class RuntimeDisplay implements DisplayService {
  /** `null` until the first step of the scripts. */
  private display: DisplayWire | null = null;

  /** Rust sends the display only after a change. */
  sync(display: DisplayWire | undefined): void {
    if (display) this.display = display;
  }

  get supports(): DisplaySupport {
    return this.read('supports');
  }

  get monitors(): readonly DisplayMonitor[] {
    return this.read('monitors');
  }

  get windowMonitor(): string | null {
    return this.read('windowMonitor');
  }

  get modes(): readonly DisplayMode[] {
    return this.read('modes');
  }

  get current(): DisplayState {
    return this.read('current');
  }

  get change(): DisplayChange {
    return this.read('change');
  }

  apply(patch: DisplayPatch, options?: { readonly confirmSeconds?: number }): void {
    checkRequiredOptions('Display.apply', patch, VALUES, "{ windowMode: 'borderless' }");
    checkOptions('Display.apply', options, ['confirmSeconds'], '{ confirmSeconds: 20 }');
    this.send('apply()', {
      op: 'apply_display',
      // Without a toJSON of the class of the patch, which can give values that nobody checked.
      patch: { ...patch },
      confirm_seconds: options?.confirmSeconds,
    });
  }

  confirm(): void {
    this.send('confirm()', { op: 'confirm_display' });
  }

  revert(): void {
    this.send('revert()', { op: 'revert_display' });
  }

  private read<K extends keyof DisplayWire>(name: K): DisplayWire[K] {
    if (!this.display) throw stepError(`Display.${name}`);
    return this.display[name];
  }

  /**
   * Rust checks the command now and gives the new state. It changes the window at the end of the
   * step, in the order of the commands, so that a save after a confirm has the new values. The
   * command is a copy, because a script can change its objects after the call.
   */
  private send(call: string, command: DisplayCommandWire): void {
    const output = stepBus.outputFor(`Display.${call}`);
    const copy = JSON.parse(JSON.stringify(command)) as DisplayCommandWire;
    const state = callDisplay(copy);
    if (this.display) this.display = { ...this.display, ...state };
    output.changeDisplay(copy);
  }
}

export const runtimeDisplay = new RuntimeDisplay();
