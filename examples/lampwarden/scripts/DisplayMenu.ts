import { Display, type DisplayPatch } from 'phi-engine/settings';
import { type Anchor, Button, Column, type ComponentUi, type Layer, Text } from 'phi-engine/ui';
import { DisplayPrompt } from './DisplayPrompt';
import { displayRows } from './displayRows';
import { menuLayer } from './menuLayer';

/** The settings of the window, with a row for each one that this computer or browser supports. */
export class DisplayMenu {
  /** Whether the player can change the window here. */
  static get isSupported(): boolean {
    return Display.supports.windowModes.length > 1;
  }

  private readonly settings: Layer;

  private readonly rows = new Column({ gap: 16, align: 'stretch' });

  private readonly layer: Layer;

  private readonly prompt: DisplayPrompt;

  /** The values of the display that the rows show, or null if the page needs new rows. */
  private shown: string | null = null;

  constructor(ui: ComponentUi, settings: Layer, anchor: Anchor) {
    this.settings = settings;
    this.layer = ui.add(
      menuLayer(
        [new Text('Display', { size: 'title' }), this.rows, new Button('Back', () => this.close())],
        { anchor, order: 2, visible: false },
      ),
    );
    this.prompt = new DisplayPrompt(anchor);
    ui.add(this.prompt.layer);
  }

  get isOpen(): boolean {
    return this.layer.visible || this.prompt.isOpen;
  }

  open(): void {
    this.shown = null;
    this.settings.visible = false;
    this.layer.visible = true;
  }

  close(): void {
    this.prompt.close();
    this.layer.visible = false;
    this.settings.visible = true;
  }

  back(): void {
    if (this.prompt.isOpen) {
      Display.revert();
    } else {
      this.close();
    }
  }

  update(): void {
    if (!this.isOpen) return;
    this.prompt.update();
    this.layer.visible = !this.prompt.isOpen;
    this.updateRows();
  }

  /** A change of the monitor also changes the list of modes, so it needs new rows. */
  private updateRows(): void {
    const { monitors, windowMonitor, modes, current } = Display;
    const { windowMode, mode, monitor } = current;
    const values = JSON.stringify([monitors, windowMonitor, modes, windowMode, mode, monitor]);
    if (values === this.shown) return;
    this.shown = values;
    [...this.rows.children].forEach((row) => this.rows.remove(row));
    displayRows((patch) => this.apply(patch)).forEach((row) => this.rows.add(row));
  }

  /**
   * New rows show the real window, because a browser possibly never starts fullscreen. With no
   * wait nothing changed, and new rows would lose the focus and the selection of the player.
   */
  private apply(patch: DisplayPatch): void {
    this.prompt.apply(patch);
    if (Display.change.state === 'waiting') this.shown = null;
  }
}
