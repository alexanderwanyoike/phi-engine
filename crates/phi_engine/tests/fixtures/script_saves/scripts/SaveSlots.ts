import { Component } from 'phi-engine/scene';
import { ProgressFile } from './progress';
import { report } from './report';

/** Saves and deletes the slots of three players. */
export class SaveSlots extends Component {
  private frame = 0;

  override onUpdate(): void {
    this.frame += 1;
    if (this.frame === 1) {
      for (const [index, name] of ['pip', 'ana', 'zoe'].entries()) {
        ProgressFile.slot(name).save({ level: index + 1, times: [] });
      }
      report(this, 'saved', ProgressFile.slots);
    }
    if (this.frame === 2) {
      ProgressFile.slot('pip').delete();
      report(this, 'deleted', {
        slots: ProgressFile.slots,
        state: ProgressFile.slot('pip').state,
        level: ProgressFile.slot('pip').load().level,
      });
    }
    if (this.frame === 3) {
      const zoe = ProgressFile.slot('zoe');
      report(this, 'later', {
        name: [zoe.name, zoe.slotName],
        slots: zoe.slots,
        level: zoe.load().level,
      });
    }
  }
}
