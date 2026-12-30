/**
 * One vibration of the gamepad. Give one strength for both motors, or one level for each motor.
 * `low` is the large motor in the left grip, and `high` is the small motor in the right grip.
 */
export type Pulse =
  | {
      readonly strength: number;
      readonly seconds: number;
      readonly low?: never;
      readonly high?: never;
    }
  | {
      readonly low: number;
      readonly high: number;
      readonly seconds: number;
      readonly strength?: never;
    };
