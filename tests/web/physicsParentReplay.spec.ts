import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import type { GameState } from './replayRecording';
import { expect, test } from './fixtures';
import { playProject, withSilentAudio } from './steppedProject';

const replays = [
  { folder: 'physics_parent_replay', title: 'a rotating parent gives the exact crate replay' },
  { folder: 'physics_compound_replay', title: 'a compound body gives the exact falling replay' },
  { folder: 'physics_2d_replay', title: 'the 2D solver gives the exact replay' },
  { folder: 'physics_platform_replay', title: 'a turning lift gives the exact character replay' },
  { folder: 'physics_joints_replay', title: '3D and 2D joints give the exact replay' },
  { folder: 'physics_contact_replay', title: 'bodies that touch give the exact contact events' },
];

for (const { folder, title } of replays) {
  const fixture = join(import.meta.dirname, '../../crates/phi_engine/tests/fixtures', folder);
  for (const basic of [false, true]) {
    test(`${title} on ${basic ? 'Basic' : 'Standard'}`, async ({ page }) => {
      const expected = (await readFile(join(fixture, 'recording.jsonl'), 'utf8'))
        .trimEnd()
        .split('\n')
        .map((line) => JSON.parse(line) as GameState);
      const actual = await playProject(
        page,
        basic,
        fixture,
        expected.map(() => ({})),
      );
      expect(actual).toEqual(withSilentAudio(expected));
    });
  }
}
