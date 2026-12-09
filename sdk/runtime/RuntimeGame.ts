import type { GameService } from '../game/GameService';
import type { EngineOutputBus } from './EngineOutputBus';
import type { PauseReason } from '../game/PauseReason';

export class RuntimeGame implements GameService {
  private bus: EngineOutputBus | null = null;

  private reason: PauseReason | null = null;

  private quitAllowed = false;

  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  sync(pauseReason: PauseReason | null, canQuit: boolean): void {
    this.reason = pauseReason;
    this.quitAllowed = canQuit;
  }

  get canQuit(): boolean {
    return this.quitAllowed;
  }

  get paused(): boolean {
    return this.reason !== null;
  }

  get pauseReason(): PauseReason | null {
    return this.reason;
  }

  pause(): void {
    this.bus?.setPaused(true);
  }

  resume(): void {
    this.bus?.setPaused(false);
  }

  quit(): void {
    this.bus?.quit();
  }
}

export const runtimeGame = new RuntimeGame();
