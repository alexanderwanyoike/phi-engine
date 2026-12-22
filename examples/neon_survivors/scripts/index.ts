import { registerComponents } from 'phi-engine/scene';
import { Theme } from 'phi-engine/ui';
import { EnemyChaser } from './EnemyChaser';
import { HUD_FONT } from './hudFonts';
import { OrbitalShield } from './OrbitalShield';
import { PauseMenu } from './PauseMenu';
import { PlayerController } from './PlayerController';
import { PlayerHud } from './PlayerHud';
import { Projectile } from './Projectile';
import { Soundtrack } from './Soundtrack';
import { WaveSpawner } from './WaveSpawner';
import { XpCrystal } from './XpCrystal';

Theme.font = HUD_FONT;

registerComponents({
  PlayerController,
  PlayerHud,
  OrbitalShield,
  PauseMenu,
  EnemyChaser,
  Projectile,
  Soundtrack,
  XpCrystal,
  WaveSpawner,
});
