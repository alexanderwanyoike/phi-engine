import { Display, type WindowMode } from 'phi-engine/settings';
import { type Anchor, Button, Choice, type ComponentUi, type Layer, Text } from 'phi-engine/ui';
import { DisplayPrompt } from './DisplayPrompt';
import { menuLayer } from './menuLayer';

const WINDOW_LABELS: Record<WindowMode, string> = {
  windowed: 'Windowed',
  borderless: 'Borderless',
  fullscreen: 'Fullscreen',
};

/** The settings of the window. */
export class DisplayMenu {
  private readonly settings: Layer;

  private readonly window = new Choice(
    'Window',
    Display.supports.windowModes.map((mode) => WINDOW_LABELS[mode]),
    (index) => Display.apply({ windowMode: Display.supports.windowModes[index] }),
  );

  private readonly layer: Layer;

  private readonly prompt: DisplayPrompt;

  constructor(ui: ComponentUi, settings: Layer, anchor: Anchor) {
    this.settings = settings;
    this.layer = ui.add(
      menuLayer(
        [
          new Text('Display', { size: 'title' }),
          this.window,
          new Button('Back', () => this.close()),
        ],
        { anchor, order: 2, visible: false },
      ),
    );
    this.prompt = new DisplayPrompt(anchor);
    ui.add(this.prompt.layer);
  }

  get isOpen(): boolean {
    return this.layer.visible;
  }

  open(): void {
    this.settings.visible = false;
    this.layer.visible = true;
  }

  close(): void {
    this.prompt.hide();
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
    // The window also changes when the time of the prompt ends.
    const { current, supports } = Display;
    this.window.selected = Math.max(0, supports.windowModes.indexOf(current.windowMode));
  }
}
