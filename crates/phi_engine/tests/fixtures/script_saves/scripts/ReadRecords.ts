import { Component } from 'phi-engine/scene';
import { RecordsFile } from './records';
import { report } from './report';

export class ReadRecords extends Component {
  override onStart(): void {
    report(this, 'records', { state: RecordsFile.state, data: RecordsFile.load() });
  }
}
