import { join } from 'node:path';
import { expect, test } from './fixtures';
import { readPlatformer2dRecording } from './replayRecording';
import { playProject, withSilentAudio } from './steppedProject';

const project = join(import.meta.dirname, '../replay/platformer-2d');

for (const basic of [false, true]) {
  test(`the 2D platformer replays the desktop states exactly on ${basic ? 'Basic' : 'Standard'}`, async ({
    page,
  }) => {
    const recording = await readPlatformer2dRecording();
    const played = await playProject(page, basic, project, recording.inputs);
    expect(played).toEqual(withSilentAudio(recording.states));
  });
}
