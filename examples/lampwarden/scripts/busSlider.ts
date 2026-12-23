import { Audio, type AudioBusName } from 'phi-engine/audio';
import { Slider } from 'phi-engine/ui';

/** The volume of the bus on a slider from 0 to 100. */
export function sliderValue(name: AudioBusName): number {
  return Math.round(Math.min(Audio.bus(name).volume, 1) * 100);
}

/** A slider from 0 to 100 for the volume of a bus. */
export function busSlider(label: string, name: AudioBusName): Slider {
  const bus = Audio.bus(name);
  return new Slider(
    label,
    (value) => {
      bus.volume = value / 100;
    },
    { min: 0, max: 100, step: 10, value: sliderValue(name) },
  );
}
