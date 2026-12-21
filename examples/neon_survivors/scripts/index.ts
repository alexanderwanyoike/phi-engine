import { registerComponents } from 'phi-engine/scene';
import { Theme } from 'phi-engine/ui';
import { EnemyChaser } from './EnemyChaser';
import { OrbitalShield } from './OrbitalShield';
import { PlayerController } from './PlayerController';
import { PlayerHud } from './PlayerHud';
import { Projectile } from './Projectile';
import { WaveSpawner } from './WaveSpawner';
import { XpCrystal } from './XpCrystal';

Theme.font = 'fonts/Exo2-Regular.ttf';

registerComponents({
  PlayerController,
  PlayerHud,
  OrbitalShield,
  EnemyChaser,
  Projectile,
  XpCrystal,
  WaveSpawner,
});
