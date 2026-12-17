import { invoke, isTauri } from '@tauri-apps/api/core'

export interface StartupStatus {
  enabled: boolean
  supported: boolean
}
export const desktopPreferences = {
  startup: (): Promise<StartupStatus> =>
    isTauri() ? invoke('get_startup') : Promise.resolve({ enabled: false, supported: false }),
  setStartup: (enabled: boolean): Promise<StartupStatus> => invoke('set_startup', { enabled }),
}
