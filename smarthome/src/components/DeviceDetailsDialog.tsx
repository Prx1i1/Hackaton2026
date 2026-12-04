import { deviceIcon, isActive, statusLabel } from "../utils/devices";
import { Dialog } from "./Dialog";
import type { Device } from "../types";

type DeviceDetailsDialogProps = {
  device: Device;
  roomName: string;
  onClose: () => void;
};

export function DeviceDetailsDialog({
  device,
  roomName,
  onClose,
}: DeviceDetailsDialogProps) {
  return (
    <Dialog onClose={onClose} title={device.name}>
      <div className="device-details">
        <span className="device-details-icon" aria-hidden="true">
          {deviceIcon(device.type)}
        </span>
        <span
          className={`device-details-status${isActive(device.status) ? " is-active" : ""}`}
        >
          <span />
          {statusLabel(device.status)}
        </span>
      </div>
      <dl className="device-properties">
        <div>
          <dt>Room</dt>
          <dd>{roomName}</dd>
        </div>
        <div>
          <dt>Type</dt>
          <dd>{device.type}</dd>
        </div>
      </dl>
    </Dialog>
  );
}
