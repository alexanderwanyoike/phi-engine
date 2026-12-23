import { Display, type DisplayPatch, Settings, type WindowMode } from 'phi-engine/settings';
import { type Anchor, Button, type Layer, Text } from 'phi-engine/ui';
import { menuLayer } from './menuLayer';

/** Asks the player to keep a change of the window. With no answer, the old window comes back. */
export class DisplayPrompt {
  readonly layer: Layer;

  private readonly question = new Text('');

  private readonly secondsLeft = new Text('');

  private windowMode: WindowMode | undefined;

  constructor(anchor: Anchor) {
    this.layer = menuLayer(
      [
        this.question,
        this.secondsLeft,
        new Button('Keep', () => {
          Display.confirm();
          Settings.save();
        }),
        new Button('Revert', () => Display.revert()),
      ],
      { anchor, order: 3, visible: false },
    );
  }

  get isOpen(): boolean {
    return this.layer.visible;
  }

  /** Changes the window, and asks the player to keep the change. */
  apply(patch: DisplayPatch): void {
    this.windowMode = patch.windowMode;
    Display.apply(patch);
  }

  update(): void {
    const { change } = Display;
    this.layer.visible = change.state === 'waiting';
    if (change.state !== 'waiting') return;
    this.question.text = this.waitsForInput
      ? 'Click or press a key to start fullscreen'
      : 'Keep these settings?';
    this.secondsLeft.text = `Revert in ${Math.ceil(change.secondsLeft)} s`;
  }

  /** Closes the prompt with no answer, which brings the old window back. */
  close(): void {
    if (!this.isOpen) return;
    Display.revert();
    this.layer.visible = false;
  }

  /** A browser does not start fullscreen from the press of a gamepad. */
  private get waitsForInput(): boolean {
    return this.windowMode === 'fullscreen' && Display.current.windowMode === 'windowed';
  }
}
