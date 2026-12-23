import { SaveFile } from 'phi-engine/save';

const ScoreFile = SaveFile.define('score', { version: 1, defaults: { best: 0 } });

export function bestScore(): number {
  return ScoreFile.load().best;
}

/** Saves only a new record, so the game does not write in each frame. */
export function reportScore(score: number): void {
  if (score > bestScore()) ScoreFile.save({ best: score });
}
