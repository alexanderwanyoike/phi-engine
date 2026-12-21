import { Button, Choice, Text, Theme } from 'phi-engine/ui';

Theme.font = 'fonts/Bangers-Regular.ttf';
export const title = new Text('GAME OVER', { font: 'fonts/Bangers-Regular.ttf', size: 64 });
export const version = new Text('v1.2', { font: null });
export const resume = new Button('Resume', () => {}, { font: 'fonts/Exo2-Regular.ttf' });
export const size = new Choice('Text size', ['100%'], () => {}, { font: null });

// @ts-expect-error A misspelt font path is not in [ui] fonts.
export const wrongTitle = new Text('GAME OVER', { font: 'fonts/Bangrs-Regular.ttf' });
// @ts-expect-error A misspelt font path is not in [ui] fonts.
Theme.font = 'fonts/Exo2-Regulr.ttf';
