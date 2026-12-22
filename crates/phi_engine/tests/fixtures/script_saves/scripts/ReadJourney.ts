import { Component } from 'phi-engine/scene';
import { JourneyFile } from './journey';
import { report } from './report';

/** Reports what the script gets from a save of an older version of the game. */
export class ReadJourney extends Component {
  override onStart(): void {
    report(this, 'journey', { state: JourneyFile.state, data: JourneyFile.load() });
  }
}
