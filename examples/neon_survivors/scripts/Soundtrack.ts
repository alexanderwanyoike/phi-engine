import { Audio, type PlayingSound } from 'phi-engine/audio';
import { Component } from 'phi-engine/scene';

/** The music of the arena. */
const MUSIC = 'assets/music/urban-shop.ogg';
const FADE_IN_SECONDS = 2;

/** Plays the music loop of the game on the music bus. */
export class Soundtrack extends Component {
  private music?: PlayingSound;

  override onStart(): void {
    this.music = Audio.play(MUSIC, { bus: 'music', loop: true, fadeInSeconds: FADE_IN_SECONDS });
  }

  /**
   * Fades the music track. The volume of the music bus belongs to the player, so the game fades
   * the track.
   */
  fadeTo(volume: number, seconds: number): void {
    this.music?.fadeTo(volume, { seconds });
  }
}
