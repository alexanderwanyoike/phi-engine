import type { Page } from '@playwright/test';

/** The audio contexts of the page. */
export interface AudioClock {
  contexts: AudioContext[];
}

declare global {
  interface Window {
    audioClock: AudioClock;
  }
}

/** Before the page loads, keeps each AudioContext, so that a test can read the audio clock. */
export const recordAudioClock = async (page: Page): Promise<void> => {
  await page.addInitScript(() => {
    const clock: AudioClock = { contexts: [] };
    window.audioClock = clock;
    const Context = window.AudioContext;
    window.AudioContext = class extends Context {
      constructor(options?: AudioContextOptions) {
        super(options);
        clock.contexts.push(this);
      }
    };
  });
};
