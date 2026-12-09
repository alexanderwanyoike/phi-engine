import type { EngineData } from './EngineData';

/** The class of a type of engine data. */
export type EngineDataClass<T extends EngineData> = abstract new (...args: never[]) => T;
