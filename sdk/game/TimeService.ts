export interface TimeService {
  readonly elapsed: number;
  readonly delta: number;
  readonly fixedDelta: number;
  readonly frame: number;
}
