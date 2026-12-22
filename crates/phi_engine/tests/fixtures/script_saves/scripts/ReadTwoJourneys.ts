import { Component } from 'phi-engine/scene';
import { JourneyFile, steps } from './journey';
import { report } from './report';

/** An upgrade step fails for the slot `main` and not for the slot `pip`. */
export class ReadTwoJourneys extends Component {
  override onStart(): void {
    const pip = JourneyFile.slot('pip');
    steps.faulty = 2;
    report(this, 'main', { state: JourneyFile.state, data: JourneyFile.load() });
    steps.faulty = 0;
    report(this, 'pip', { state: pip.state, data: pip.load() });
    JourneyFile.save({ route: 'saved', coins: 1 });
  }
}
