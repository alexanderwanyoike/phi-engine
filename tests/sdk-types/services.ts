import { Audio } from 'phi-engine/audio';
import { Game, Time } from 'phi-engine/game';
import { Input } from 'phi-engine/input';
import type { Vector2 } from 'phi-engine/math';
import { Camera, PostProcess } from 'phi-engine/render';
import { SaveFile } from 'phi-engine/save';
import { Scene } from 'phi-engine/scene';
import { Settings } from 'phi-engine/settings';

// @ts-expect-error The runtime alone attaches the audio service.
export type AudioAttach = (typeof Audio)['attach'];
// @ts-expect-error The runtime alone attaches the game service.
export type GameAttach = (typeof Game)['attach'];
// @ts-expect-error The runtime alone syncs the game service.
export type GameSync = (typeof Game)['sync'];
// @ts-expect-error The runtime alone syncs the time service.
export type TimeSync = (typeof Time)['sync'];
// @ts-expect-error The runtime alone attaches the input service.
export type InputAttach = (typeof Input)['attach'];
// @ts-expect-error The runtime alone syncs the input service.
export type InputSync = (typeof Input)['sync'];
// @ts-expect-error The runtime alone attaches the camera service.
export type CameraAttach = (typeof Camera)['attach'];
// @ts-expect-error The runtime alone attaches the post-process service.
export type PostProcessAttach = (typeof PostProcess)['attach'];
// @ts-expect-error The runtime alone attaches the save service.
export type SaveFileAttach = (typeof SaveFile)['attach'];
// @ts-expect-error The runtime alone syncs the save service.
export type SaveFileSync = (typeof SaveFile)['sync'];
// @ts-expect-error The runtime alone attaches the scene service.
export type SceneAttach = (typeof Scene)['attach'];
// @ts-expect-error The runtime alone attaches the settings service.
export type SettingsAttach = (typeof Settings)['attach'];
// @ts-expect-error The runtime alone syncs the settings service.
export type SettingsSync = (typeof Settings)['beginStep'];
// @ts-expect-error Mouse position is the only public name.
export type RemovedMouseNdc = (typeof Input)['mouseNdc'];

// @ts-expect-error The elapsed time is read-only.
Time.elapsed = 3;
// @ts-expect-error The delta time is read-only.
Time.delta = 3;
// @ts-expect-error The fixed delta time is read-only.
Time.fixedDelta = 3;
// @ts-expect-error The frame number is read-only.
Time.frame = 3;

export const position: Vector2 = Input.mousePosition();
export const movement: Vector2 = Input.mouseDelta();
Settings.textScale = 1.5;
