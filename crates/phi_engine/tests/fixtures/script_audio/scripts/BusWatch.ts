import { Audio } from 'phi-engine/audio';
import { Component } from 'phi-engine/scene';
import { report } from './report';

/** Reads the volume of the music bus in each step, while a tool changes it between steps. */
export class BusWatch extends Component {
  private readonly seen: number[] = [];

  override onUpdate(): void {
    this.seen.push(Audio.bus('music').volume);
    if (this.seen.length === 6) report(this, 'seen', this.seen);
  }
}
