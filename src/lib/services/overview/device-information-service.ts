import { invoke } from '@tauri-apps/api/core';

import { DEVICE_INFORMATION_SCHEMA_VERSION, type DeviceInformation } from '@/lib/models/overview/overview';

export class DeviceInformationService {
  static async read(): Promise<DeviceInformation> {
    const information = await invoke<DeviceInformation>('get_device_information');
    // An incompatible native build must not be shown as plausible device facts.
    if (information.schemaVersion !== DEVICE_INFORMATION_SCHEMA_VERSION) {
      throw new Error('unsupported device information schema');
    }
    return information;
  }
}
