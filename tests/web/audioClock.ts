import type { Page } from '@playwright/test';

/** The audio contexts of the page and the time of each audio callback, in milliseconds. */
export interface AudioClock {
  contexts: AudioContext[];
  callbacks: number[];
}

declare global {
  interface Window {
    audioClock: AudioClock;
  }
}

/**
 * Before the page loads, keeps each AudioContext and times each `ended` listener of an audio
 * source. cpal schedules each output buffer from the `ended` listener of the one before, and
 * kira mixes the next buffer in that listener, so its time is the audio work of one callback.
 */
export const recordAudioClock = async (page: Page): Promise<void> => {
  await page.addInitScript(() => {
    const clock: AudioClock = { contexts: [], callbacks: [] };
    window.audioClock = clock;
    const Context = window.AudioContext;
    window.AudioContext = class extends Context {
      constructor(options?: AudioContextOptions) {
        super(options);
        clock.contexts.push(this);
      }
    };
    type Listen = (this: EventTarget, ...args: Parameters<EventTarget['addEventListener']>) => void;
    const listen = Object.getOwnPropertyDescriptor(EventTarget.prototype, 'addEventListener')
      ?.value as Listen;
    EventTarget.prototype.addEventListener = function timedListener(
      this: EventTarget,
      type: string,
      listener: EventListenerOrEventListenerObject | null,
      options?: AddEventListenerOptions | boolean,
    ) {
      if (
        !(this instanceof AudioScheduledSourceNode) ||
        type !== 'ended' ||
        typeof listener !== 'function'
      ) {
        listen.call(this, type, listener, options);
        return;
      }
      const timed = (event: Event) => {
        const start = performance.now();
        listener.call(this, event);
        clock.callbacks.push(performance.now() - start);
      };
      listen.call(this, type, timed, options);
    };
  });
};

/** The count, the longest and the middle time of the callbacks from `from` on. */
export const callbackTimes = (
  callbacks: number[],
  from = 0,
): { count: number; longest: number; median: number } => {
  const sorted = callbacks.slice(from).sort((a, b) => a - b);
  return {
    count: sorted.length,
    longest: sorted[sorted.length - 1] ?? 0,
    median: sorted[Math.floor(sorted.length / 2)] ?? 0,
  };
};
