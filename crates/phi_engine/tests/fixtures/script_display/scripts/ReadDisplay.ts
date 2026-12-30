import { Component } from 'phi-engine/scene';
import { Display } from 'phi-engine/settings';
import { errorOf } from './errorOf';
import { report } from './report';

const moduleError = errorOf(() => Display.modes);

/** Reports what a module gets before the first step, and what the first step gets. */
export class ReadDisplay extends Component {
  override onStart(): void {
    const { supports, monitors, windowMonitor, modes, current, change } = Display;
    report(this, 'module', { error: moduleError });
    report(this, 'display', { supports, monitors, windowMonitor, modes, current, change });
  }
}
