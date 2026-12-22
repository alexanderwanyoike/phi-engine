import { Component } from 'phi-engine/scene';
import { JourneyFile, steps } from './journey';
import { report } from './report';

/** Reads a save of an older version of the game, and can then save and fail in the same step. */
export class ReadJourney extends Component {
  /** The upgrade step that fails, or 0. */
  faulty = 0;

  fault = 'throws';

  delete = false;

  save = false;

  fail = false;

  private frames = 0;

  override onStart(): void {
    steps.faulty = this.faulty;
    steps.fault = this.fault;
    report(this, 'journey', { state: JourneyFile.state, data: JourneyFile.load() });
    if (this.delete) JourneyFile.delete();
    if (this.save) JourneyFile.save({ route: 'saved', coins: 1 });
    if (this.fail) throw new Error('This step fails.');
  }

  override onUpdate(): void {
    this.frames += 1;
    if (this.frames < 3) return;
    report(this, 'later', { state: JourneyFile.state, data: JourneyFile.load() });
    report(this, 'steps', steps.ran);
  }
}
