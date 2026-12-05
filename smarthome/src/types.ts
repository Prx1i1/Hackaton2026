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
  color?: string;
  targetTemperature?: number;
  targetHumidity?: number;
  position?: number;
  currentTemperature?: number;
  currentHumidity?: number;
  currentCo2?: number;
  smokeDetected?: boolean;
  waterLeakDetected?: boolean;
  batteryLevel?: number;
  lastReportedAt?: number;
};

export type DeviceSettingsUpdate = Pick<
  DeviceSettings,
  "power" | "brightness" | "color" | "targetTemperature" | "targetHumidity" | "position"
> & { roomId?: string };

export type HomeSnapshot = {
  rooms: Room[];
  devices: Device[];
  automationEnabled: boolean;
  heatingAiRoomIds: string[];
  lightingAiRoomIds: string[];
  localTime: string;
  timeOverride: string | null;
  outdoorTemperature: number;
  energyPricePerKwh: number;
  scenes: Scene[];
  heatingHoldUntilByRoom: Record<string, number>;
  lightingHoldUntilByRoom: Record<string, number>;
  activeDemoScenario: DemoScenario | null;
};

export type AiCategory = "heating" | "lighting";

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
  targetTemperature?: number;
  targetChangeSource?: "manual" | "AI" | "scene";
  estimatedPowerWatts: number;
  estimatedEnergyWh: number;
};

export type SceneSchedule = {
  time: string;
  days: number[];
};

export type Scene = {
  id: string;
  name: string;
  actions: Array<{
    deviceId: string;
    power: boolean | null;
    brightness: number | null;
    color: string | null;
    targetTemperature: number | null;
    targetHumidity: number | null;
    position: number | null;
  }>;
  schedule: SceneSchedule | null;
  lastTriggeredDay: number | null;
};

export type DemoScenario =
  | "co2-spike"
  | "smoke-alarm"
  | "water-leak"
  | "overheat"
  | "low-battery"
  | "sensor-offline"
  | "heat-wave";

export type Appearance = "light" | "dark";
