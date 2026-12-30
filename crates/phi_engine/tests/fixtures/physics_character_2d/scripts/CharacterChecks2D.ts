import { CharacterBody2D, type MotionMode } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

/** Each wrong value names the 2D class, and the motion mode error names the two modes. */
export class CharacterChecks2D extends Component {
  override onStart(): void {
    const body = this.get(CharacterBody2D);
    if (!body) throw new Error('Expected a 2D character.');
    const flying = 'flying' as MotionMode;
    const checks: [() => void, string[]][] = [
      [() => { body.safeMargin = 0; }, ['CharacterBody2D.safeMargin', 'It got 0']],
      [() => { body.floorMaxAngle = Math.PI; }, ['CharacterBody2D.floorMaxAngle', `It got ${Math.PI}`]],
      [() => { body.motionMode = flying; }, ['CharacterBody2D.motionMode', "'grounded' or 'floating'", 'It got "flying"']],
      [() => new CharacterBody2D({ motionMode: flying }), ['CharacterBody2D.motionMode', "'grounded' or 'floating'"]],
      [() => new CharacterBody2D({ bogus: 1 } as never), ['CharacterBody2D', 'bogus']],
    ];
    checks.forEach(([check, texts], index) => {
      try {
        check();
      } catch (error) {
        const message = error instanceof Error ? error.message : String(error);
        if (texts.every((text) => message.includes(text))) return;
        throw new Error(`Check ${index} gave a wrong error: ${message}`);
      }
      throw new Error(`Check ${index} gave no error.`);
    });
    if (body.motionMode !== 'grounded' || body.safeMargin !== 0.01) {
      throw new Error('A wrong value must not change the character.');
    }
  }
}
