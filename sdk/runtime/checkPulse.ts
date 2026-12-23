import type { Pulse } from '../input/Pulse';
import { describe } from './describe';
import { isRecord } from './isRecord';
import type { VibrateWire } from './VibrateWire';

const CALL = 'Input.vibrate()';
const STRENGTH_EXAMPLE = '{ strength: 0.5, seconds: 0.2 }';
const LEVELS_EXAMPLE = '{ low: 0.8, high: 0.2, seconds: 0.2 }';

function checkLevel(kind: string, value: unknown, example: string): number {
  if (typeof value !== 'number' || !(value >= 0 && value <= 1)) {
    throw new RangeError(
      `${CALL} needs ${kind} from 0 to 1, such as ${example}. It got ${describe(value)}.`,
    );
  }
  return value;
}

/** Rust keeps the time as an f32, so a time that is more than 0 must stay more than 0 there. */
function checkSeconds(value: unknown, example: string): number {
  if (typeof value !== 'number' || !(Math.fround(value) > 0 && value <= 5)) {
    throw new RangeError(
      `${CALL} needs more than 0 and at most 5 seconds, such as ${example}. It got ${describe(value)}.`,
    );
  }
  return value;
}

/** Checks a pulse of a script, and gives it with one level for each motor. */
export function checkPulse(pulse: Pulse): VibrateWire {
  const value: unknown = pulse;
  if (!isRecord(value)) {
    throw new TypeError(
      `${CALL} needs a pulse, such as ${STRENGTH_EXAMPLE}. It got ${describe(value)}.`,
    );
  }
  const hasLevels = value.low !== undefined || value.high !== undefined;
  if (hasLevels && value.strength !== undefined) {
    throw new TypeError(
      `${CALL} needs one strength or a low and a high level, not both, such as ${STRENGTH_EXAMPLE} or ${LEVELS_EXAMPLE}.`,
    );
  }
  if (!hasLevels) {
    const strength = checkLevel('a strength', value.strength, STRENGTH_EXAMPLE);
    return {
      low: strength,
      high: strength,
      seconds: checkSeconds(value.seconds, STRENGTH_EXAMPLE),
    };
  }
  return {
    low: checkLevel('a low level', value.low, LEVELS_EXAMPLE),
    high: checkLevel('a high level', value.high, LEVELS_EXAMPLE),
    seconds: checkSeconds(value.seconds, LEVELS_EXAMPLE),
  };
}
