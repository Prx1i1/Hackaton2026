export type Room = {
  id: string;
  name: string;
  icon?: string;
  deviceIds: string[];
};

export type Device = {
  id: string;
  name: string;
  type: string;
  roomId: string;
  status: string | boolean;
};

export type NewDevice = {
  name: string;
  type: string;
  roomId: string;
};

export type Appearance = "light" | "dark";
