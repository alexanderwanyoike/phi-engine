import { Settings, type SettingsSaveState, type SettingsService } from 'phi-engine/settings';
// @ts-expect-error Only `phi-engine/settings` exports the settings.
export { Settings as InterfaceSettings } from 'phi-engine/ui';
// @ts-expect-error Only `phi-engine/settings` exports the type of the settings.
export type { SettingsService as InterfaceSettingsService } from 'phi-engine/ui';

export const service: SettingsService = Settings;

Settings.textScale = 1.5;
Settings.reset();
Settings.save();

// @ts-expect-error A text scale is a number.
Settings.textScale = '150%';
// @ts-expect-error The state is read-only.
Settings.saveState = { state: 'saved' };
// @ts-expect-error The save has all settings.
Settings.save({ textScale: 1.5 });

export const reasonOf = (state: SettingsSaveState): string =>
  state.state === 'failed' ? state.reason : '';

type NotFailed = Exclude<SettingsSaveState, { state: 'failed' }>;
// @ts-expect-error Only a failed state has a reason.
export type NotFailedReason = NotFailed['reason'];
// @ts-expect-error No state has this name.
export const wrongState: SettingsSaveState = { state: 'done' };
