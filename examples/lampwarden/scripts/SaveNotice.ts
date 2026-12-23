import { Settings } from 'phi-engine/settings';
import { Column, type Layer, Text, Theme } from 'phi-engine/ui';

/** Tells the player, below a menu, that the game could not save the settings. */
export class SaveNotice {
  private readonly menu: Layer;

  private readonly panel = new Column({ padding: 16, gap: 4, background: Theme.panel }, [
    new Text('Phi could not save the settings.'),
    new Text('They stay until you close the game.'),
  ]);

  constructor(menu: Layer) {
    this.menu = menu;
  }

  /** The disk answers some steps after the save, so call it in each step. */
  update(): void {
    const isShown = this.panel.parent !== null;
    const hasFailed = Settings.saveState.state === 'failed';
    if (hasFailed && !isShown) this.menu.add(this.panel);
    if (!hasFailed && isShown) this.menu.remove(this.panel);
  }
}
