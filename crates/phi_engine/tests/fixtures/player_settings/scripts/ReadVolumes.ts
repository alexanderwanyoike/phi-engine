import { Component } from 'phi-engine/scene';
import { report } from './report';
import { volumes } from './volumes';

/** Reports the volumes that a script gets in its first step. */
export class ReadVolumes extends Component {
  override onStart(): void {
    report(this, 'volumes', volumes());
  }
}
