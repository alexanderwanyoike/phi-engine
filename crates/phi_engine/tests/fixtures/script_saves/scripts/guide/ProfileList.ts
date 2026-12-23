import { Component } from 'phi-engine/scene';
import { Column, Layer, Text } from 'phi-engine/ui';
import { LevelsFile } from './levelsFile';

const PLAYERS = ['pip', 'mara', 'noor'];

function profileText(player: string): string {
  const profile = LevelsFile.slot(player);
  if (profile.state.state === 'recovered') {
    return `${player}: the save was damaged, so a new one starts`;
  }
  return `${player}: level ${profile.load().highestLevel}`;
}

/** Shows the level of each player. */
export class ProfileList extends Component {
  override onStart(): void {
    const rows = PLAYERS.map((player) => new Text(profileText(player)));
    this.ui.add(new Layer({ anchor: 'center' }, [new Column({ gap: 12 }, rows)]));
  }
}
