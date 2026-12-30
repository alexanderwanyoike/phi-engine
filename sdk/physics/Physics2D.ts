import type { Physics2DService } from './Physics2DService';
import { RuntimePhysics2D } from './RuntimePhysics2D';

export const runtimePhysics2d = new RuntimePhysics2D();

export const Physics2D: Physics2DService = runtimePhysics2d;
