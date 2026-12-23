import { Audio } from 'phi-engine/audio';

/** The master volume, and the volume and the mute of the music bus. */
export function volumes(): object {
  const music = Audio.bus('music');
  return { master: Audio.volume, music: music.volume, muted: music.muted };
}
