import { Audio, type AudioBusName } from 'phi-engine/audio';
import { Slider } from 'phi-engine/ui';

/** A settings slider for a bus, from the API review. */
export function busSlider(label: string, name: AudioBusName): Slider {
  const bus = Audio.bus(name);
  return new Slider(
    label,
    (value) => {
      bus.volume = value / 100;
    },
    { min: 0, max: 100, step: 10, value: Math.round(Math.min(bus.volume, 1) * 100) },
  );
}

Audio.bus('music').fadeTo(0.3, { seconds: 0.4 });
Audio.bus('music').muted = true;
Audio.bus('effects').stopAll();
Audio.bus('effects').stopAll({ fadeSeconds: 1 });
Audio.volume = 0.8;

// @ts-expect-error The time of a fade goes in { seconds }.
Audio.bus('music').fadeTo(0.3, 0.4);
// @ts-expect-error The name of a bus is read-only.
Audio.bus('music').name = 'effects';
