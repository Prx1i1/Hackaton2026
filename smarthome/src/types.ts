export type Room = {
  id: string;
  name: string;
  icon?: string | null;
  deviceIds: string[];
};

export type Device = {
  id: string;
  name: string;
  type: string;
  roomId: string | null;
  status: string | boolean;
  settings: DeviceSettings;
};

export type DeviceSettings = {
  power?: boolean;
  brightness?: number;
  targetTemperature?: number;
  targetHumidity?: number;
  position?: number;
  currentTemperature?: number;
  currentHumidity?: number;
  currentCo2?: number;
  smokeDetected?: boolean;
  waterLeakDetected?: boolean;
  batteryLevel?: number;
};

export type DeviceSettingsUpdate = Pick<
  DeviceSettings,
  "power" | "brightness" | "targetTemperature" | "targetHumidity" | "position"
> & { roomId?: string };

export type HomeSnapshot = {
  rooms: Room[];
  devices: Device[];
  automationEnabled: boolean;
};

export type NewDevice = {
  name: string;
  type: string;
  roomId: string | null;
};

export type TemperatureSample = {
  roomId: string;
  recordedAt: number;
  temperature: number;
  humidity: number;
};

export type Appearance = "light" | "dark";
