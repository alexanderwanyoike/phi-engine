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

/** Settings of the player. A game does not change a bus for its own effects. */
export function applyAudioSettings(music: number, muteEffects: boolean): void {
  Audio.bus('music').fadeTo(music, { seconds: 0.2 });
  Audio.bus('effects').muted = muteEffects;
  Audio.volume = 0.8;
}

export function stopEffects(): void {
  Audio.bus('effects').stopAll();
  Audio.bus('effects').stopAll({ fadeSeconds: 1 });
}

// @ts-expect-error The time of a fade goes in { seconds }.
Audio.bus('music').fadeTo(0.3, 0.4);
// @ts-expect-error The name of a bus is read-only.
Audio.bus('music').name = 'effects';
