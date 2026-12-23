/**
 * How the window covers the display. `borderless` covers it at the video mode of the display, and
 * `fullscreen` can change that mode. In a browser, `fullscreen` covers the display at its mode, and
 * it starts only after a click or a key press of the player.
 */
export type WindowMode = 'windowed' | 'borderless' | 'fullscreen';
