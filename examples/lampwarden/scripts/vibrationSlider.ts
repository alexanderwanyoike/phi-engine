import { Input } from 'phi-engine/input';
import { Settings } from 'phi-engine/settings';
import { Slider } from 'phi-engine/ui';
import { PULSES } from './pulses';

/** The vibration strength of the player on a slider from 0 to 100. */
export function vibrationValue(): number {
  return Math.round(Settings.vibration * 100);
}

/** A slider from 0 to 100 for the vibration strength. Each change plays `PULSES.strengthCheck`. */
export function vibrationSlider(): Slider {
  return new Slider(
    'Vibration',
    (value) => {
      Settings.vibration = value / 100;
      // The commands keep their order, so the pulse has the new strength. A drag gives many
      // steps, and the stop keeps only the last pulse.
      Input.stopVibration();
      Input.vibrate(PULSES.strengthCheck);
    },
    { min: 0, max: 100, step: 10, value: vibrationValue() },
  );
}
