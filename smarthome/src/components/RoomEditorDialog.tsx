import { useState, type DragEvent, type FormEvent } from "react";
import type { Device, Room } from "../types";
import { deviceIcon } from "../utils/devices";
import { DeviceOptionsMenu } from "./DeviceOptionsMenu";
import { Dialog } from "./Dialog";

type RoomEditorDialogProps = {
  rooms: Room[];
  devices: Device[];
  onClose: () => void;
  onAddRoom: (name: string) => Promise<void>;
  onRenameRoom: (roomId: string, name: string) => Promise<void>;
  onDeleteRoom: (roomId: string) => Promise<void>;
  onReorderRooms: (roomIds: string[]) => Promise<void>;
  onMoveDevice: (deviceId: string, roomId: string | null) => Promise<void>;
  onDeleteDevice: (deviceId: string) => Promise<void>;
};

function getErrorMessage(error: unknown) {
  if (error instanceof Error) return error.message;
  if (typeof error === "string") return error;
  return "Could not update rooms.";
}

export function RoomEditorDialog({
  rooms,
  devices,
  onClose,
  onAddRoom,
  onRenameRoom,
  onDeleteRoom,
  onReorderRooms,
  onMoveDevice,
  onDeleteDevice,
}: RoomEditorDialogProps) {
  const [newRoomName, setNewRoomName] = useState("");
  const [editingRoomId, setEditingRoomId] = useState("");
  const [roomNameDraft, setRoomNameDraft] = useState("");
  const [confirmingRoomId, setConfirmingRoomId] = useState("");
  const [pendingAction, setPendingAction] = useState("");
  const [error, setError] = useState("");
  const [draggedRoomId, setDraggedRoomId] = useState("");
  const [draggedDeviceId, setDraggedDeviceId] = useState("");
  const [dropTargetRoomId, setDropTargetRoomId] = useState("");
  const [unassignedDropActive, setUnassignedDropActive] = useState(false);

  async function runAction(action: string, callback: () => Promise<void>) {
    setPendingAction(action);
    setError("");
    try {
      await callback();
    } catch (actionError) {
      setError(getErrorMessage(actionError));
    } finally {
      setPendingAction("");
    }
  }

  async function addRoom(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const name = newRoomName.trim();
    if (!name) {
      setError("Enter a room name.");
      return;
    }
    await runAction("add", async () => {
      await onAddRoom(name);
      setNewRoomName("");
    });
  }

  async function saveRoomName(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!editingRoomId) return;
    const roomId = editingRoomId;
    const name = roomNameDraft.trim();
    await runAction(`rename:${roomId}`, async () => {
      await onRenameRoom(roomId, name);
      setEditingRoomId("");
    });
  }

  async function deleteRoom(roomId: string) {
    await runAction(`delete:${roomId}`, async () => {
      await onDeleteRoom(roomId);
      setConfirmingRoomId("");
    });
  }

  async function moveRoom(roomId: string, direction: -1 | 1) {
    const index = rooms.findIndex((room) => room.id === roomId);
    const targetIndex = index + direction;
    if (index < 0 || targetIndex < 0 || targetIndex >= rooms.length) return;
    const orderedIds = rooms.map((room) => room.id);
    [orderedIds[index], orderedIds[targetIndex]] = [
      orderedIds[targetIndex],
      orderedIds[index],
    ];
    await runAction("reorder", async () => onReorderRooms(orderedIds));
  }

  async function reorderRoomAt(roomId: string, targetRoomId: string) {
    if (roomId === targetRoomId) return;
    const orderedIds = rooms.map((room) => room.id);
    const sourceIndex = orderedIds.indexOf(roomId);
    const targetIndex = orderedIds.indexOf(targetRoomId);
    if (sourceIndex < 0 || targetIndex < 0) return;
    orderedIds.splice(sourceIndex, 1);
    orderedIds.splice(targetIndex, 0, roomId);
    await runAction("reorder", async () => onReorderRooms(orderedIds));
  }

  async function moveDeviceToRoom(deviceId: string, roomId: string | null) {
    const device = devices.find((item) => item.id === deviceId);
    if (!device || device.roomId === roomId) return;
    await runAction(`move:${deviceId}`, () => onMoveDevice(deviceId, roomId));
  }

  function startDeviceDrag(
    event: DragEvent<HTMLDivElement>,
    deviceId: string,
  ) {
    if (pendingAction) {
      event.preventDefault();
      return;
    }
    event.dataTransfer.setData("application/x-smarthome-device", deviceId);
    event.dataTransfer.effectAllowed = "move";
    setDraggedDeviceId(deviceId);
  }

  function handleRoomDrop(
    event: DragEvent<HTMLElement>,
    roomId: string,
  ) {
    event.preventDefault();
    setDropTargetRoomId("");
    setUnassignedDropActive(false);
    const deviceId = event.dataTransfer.getData("application/x-smarthome-device");
    const movedRoomId = event.dataTransfer.getData("application/x-smarthome-room");
    if (deviceId) void moveDeviceToRoom(deviceId, roomId);
    else if (movedRoomId) void reorderRoomAt(movedRoomId, roomId);
  }

  const unassignedDevices = devices.filter((device) => device.roomId === null);

  return (
    <Dialog
      onClose={onClose}
      panelClassName="room-editor-dialog-panel"
      title="Edit rooms"
    >
      <p className="room-editor-intro">
        Drag room handles to reorder and drag devices between rooms or into
        Unassigned. Device menus and arrow buttons are also available.
      </p>

      <form className="room-create-form" onSubmit={addRoom}>
        <label>
          <span className="visually-hidden">New room name</span>
          <input
            maxLength={80}
            onChange={(event) => setNewRoomName(event.currentTarget.value)}
            placeholder="Add a room, e.g. Dining room"
            value={newRoomName}
          />
        </label>
        <button className="primary-button" disabled={pendingAction !== ""} type="submit">
          Add room
        </button>
      </form>

      {error && (
        <p className="room-editor-error" role="alert">
          {error}
        </p>
      )}

      <div className="room-editor-list">
        {rooms.map((room, index) => {
          const roomDevices = devices.filter(
            (device) => device.roomId === room.id,
          );
          const isEditing = editingRoomId === room.id;
          const actionPending = pendingAction !== "";

          return (
            <section
              className={`room-editor-item${dropTargetRoomId === room.id ? " is-drop-target" : ""}${draggedRoomId === room.id ? " is-dragging" : ""}`}
              key={room.id}
              onDragLeave={(event) => {
                if (!event.currentTarget.contains(event.relatedTarget as Node | null)) {
                  setDropTargetRoomId("");
                }
              }}
              onDragOver={(event) => {
                if (
                  event.dataTransfer.types.includes("application/x-smarthome-device") ||
                  event.dataTransfer.types.includes("application/x-smarthome-room")
                ) {
                  event.preventDefault();
                  setDropTargetRoomId(room.id);
                }
              }}
              onDrop={(event) => handleRoomDrop(event, room.id)}
            >
              <div className="room-editor-room-heading">
                {isEditing ? (
                  <form className="room-rename-form" onSubmit={saveRoomName}>
                    <input
                      autoFocus
                      maxLength={80}
                      onChange={(event) =>
                        setRoomNameDraft(event.currentTarget.value)
                      }
                      value={roomNameDraft}
                    />
                    <button
                      className="primary-button"
                      disabled={actionPending}
                      type="submit"
                    >
                      Save
                    </button>
                    <button
                      className="secondary-button"
                      onClick={() => setEditingRoomId("")}
                      type="button"
                    >
                      Cancel
                    </button>
                  </form>
                ) : (
                  <>
                    <div className="room-editor-title">
                      <button
                        aria-label={`Drag to reorder ${room.name}`}
                        className="room-drag-handle"
                        draggable={!actionPending}
                        onDragEnd={() => {
                          setDraggedRoomId("");
                          setDropTargetRoomId("");
                        }}
                        onDragStart={(event) => {
                          event.dataTransfer.setData(
                            "application/x-smarthome-room",
                            room.id,
                          );
                          event.dataTransfer.effectAllowed = "move";
                          setDraggedRoomId(room.id);
                        }}
                        title="Drag to reorder room"
                        type="button"
                      >
                        ⠿
                      </button>
                      <h3>{room.name}</h3>
                      <span>
                        {roomDevices.length}{" "}
                        {roomDevices.length === 1 ? "device" : "devices"}
                      </span>
                    </div>
                    <div className="room-editor-actions">
                      <div className="room-reorder-actions">
                        <button
                          aria-label={`Move ${room.name} up`}
                          disabled={index === 0 || actionPending}
                          onClick={() => void moveRoom(room.id, -1)}
                          title="Move room up"
                          type="button"
                        >
                          ↑
                        </button>
                        <button
                          aria-label={`Move ${room.name} down`}
                          disabled={index === rooms.length - 1 || actionPending}
                          onClick={() => void moveRoom(room.id, 1)}
                          title="Move room down"
                          type="button"
                        >
                          ↓
                        </button>
                      </div>
                      <button
                        className="room-edit-action"
                        disabled={actionPending}
                        onClick={() => {
                          setRoomNameDraft(room.name);
                          setEditingRoomId(room.id);
                          setError("");
                        }}
                        type="button"
                      >
                        Rename
                      </button>
                      <button
                        className="room-edit-action is-danger"
                        disabled={actionPending}
                        onClick={() => {
                          setConfirmingRoomId(room.id);
                          setError("");
                        }}
                        type="button"
                      >
                        Remove
                      </button>
                    </div>
                  </>
                )}
              </div>

              {confirmingRoomId === room.id && (
                <div className="room-delete-confirmation">
                  <p>
                    Remove “{room.name}”? Its devices will stay in your home as
                    unassigned devices.
                  </p>
                  <div className="transfer-actions">
                    <button
                      className="secondary-button"
                      disabled={actionPending}
                      onClick={() => setConfirmingRoomId("")}
                      type="button"
                    >
                      Cancel
                    </button>
                    <button
                      className="danger-button"
                      disabled={actionPending}
                      onClick={() => void deleteRoom(room.id)}
                      type="button"
                    >
                      {pendingAction === `delete:${room.id}`
                        ? "Removing…"
                        : "Remove room"}
                    </button>
                  </div>
                </div>
              )}

              <div className="room-editor-devices">
                {roomDevices.length === 0 ? (
                  <span className="room-editor-empty">No devices in this room</span>
                ) : (
                  roomDevices.map((device) => (
                    <div
                      className={`room-editor-device${draggedDeviceId === device.id ? " is-dragging" : ""}`}
                      draggable={!actionPending}
                      key={device.id}
                      onDragEnd={() => {
                        setDraggedDeviceId("");
                        setDropTargetRoomId("");
                        setUnassignedDropActive(false);
                      }}
                      onDragStart={(event) => startDeviceDrag(event, device.id)}
                    >
                      <span className="device-icon" aria-hidden="true">
                        {deviceIcon(device.type)}
                      </span>
                      <span className="device-name">{device.name}</span>
                      <DeviceOptionsMenu
                        device={device}
                        onDelete={onDeleteDevice}
                        onMove={onMoveDevice}
                        rooms={rooms}
                      />
                    </div>
                  ))
                )}
              </div>
            </section>
          );
        })}
      </div>

      <section
        className={`unassigned-devices-section${unassignedDropActive ? " is-drop-target" : ""}`}
        onDragLeave={(event) => {
          if (!event.currentTarget.contains(event.relatedTarget as Node | null)) {
            setUnassignedDropActive(false);
          }
        }}
        onDragOver={(event) => {
          if (event.dataTransfer.types.includes("application/x-smarthome-device")) {
            event.preventDefault();
            setUnassignedDropActive(true);
          }
        }}
        onDrop={(event) => {
          event.preventDefault();
          setUnassignedDropActive(false);
          const deviceId = event.dataTransfer.getData("application/x-smarthome-device");
          if (deviceId) void moveDeviceToRoom(deviceId, null);
        }}
      >
        <div className="room-editor-title">
          <h3>Unassigned devices</h3>
          <span>{unassignedDevices.length}</span>
        </div>
        <p>These devices are kept when their room is removed. You can assign them later.</p>
        {unassignedDevices.length === 0 ? (
          <span className="room-editor-empty">No unassigned devices</span>
        ) : (
          <div className="room-editor-devices">
            {unassignedDevices.map((device) => (
              <div
                className={`room-editor-device${draggedDeviceId === device.id ? " is-dragging" : ""}`}
                draggable={pendingAction === ""}
                key={device.id}
                onDragEnd={() => {
                  setDraggedDeviceId("");
                  setUnassignedDropActive(false);
                }}
                onDragStart={(event) => startDeviceDrag(event, device.id)}
              >
                <span className="device-icon" aria-hidden="true">
                  {deviceIcon(device.type)}
                </span>
                <span className="device-name">{device.name}</span>
                <DeviceOptionsMenu
                  device={device}
                  onDelete={onDeleteDevice}
                  onMove={onMoveDevice}
                  rooms={rooms}
                />
              </div>
            ))}
          </div>
        )}
      </section>
    </Dialog>
  );
}
