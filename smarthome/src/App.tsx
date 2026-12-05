import { useState } from "react";
import { AddDeviceDialog } from "./components/AddDeviceDialog";
import { AiAutomationToggle } from "./components/AiAutomationToggle";
import { RoomCard } from "./components/RoomCard";
import { RoomEditorDialog } from "./components/RoomEditorDialog";
import { RoomDetailsDialog } from "./components/RoomDetailsDialog";
import { ScenesPanel } from "./components/ScenesPanel";
import { DemoScenarios } from "./components/DemoScenarios";
import { SafetyAlerts } from "./components/SafetyAlerts";
import { SettingsMenu } from "./components/SettingsMenu";
import { SafetyHistoryDialog } from "./components/SafetyHistoryDialog";
import { useAppearance } from "./hooks/useAppearance";
import { useHomeData } from "./hooks/useHomeData";
import { useSafetyMonitor } from "./hooks/useSafetyMonitor";
import type { Device, Room } from "./types";
import { isActive } from "./utils/devices";
import "./App.css";

function App() {
  const {
    rooms,
    devices,
    loading,
    error,
    refreshError,
    refreshing,
    retry,
    refreshHome,
    addDevice,
    addRoom,
    renameRoom,
    deleteRoom,
    reorderRooms,
    deleteDevice,
    updateDeviceSettings,
    moveDevice,
    automationEnabled,
    outdoorTemperature,
    heatingAiRoomIds,
    lightingAiRoomIds,
    automationPending,
    automationError,
    changeAutomation,
    changeRoomAutomation,
    holdRoomAi,
    enableHeatingEverywhere,
    enableAllTypesEverywhere,
    localTime,
    timeOverride,
    timePending,
    timeError,
    changeTimeOverride,
    scenes,
    captureScene,
    activateScene,
    deleteScene,
    heatingHoldUntilByRoom,
    lightingHoldUntilByRoom,
    energyPricePerKwh,
    updateEnergyPrice,
    activeDemoScenario,
    changeDemoScenario,
  } = useHomeData();
  const { appearance, setAppearance, nativeThemeError } = useAppearance();
  const safety = useSafetyMonitor(devices, rooms);
  const [addingDevice, setAddingDevice] = useState(false);
  const [editingRooms, setEditingRooms] = useState(false);
  const [showSafetyHistory, setShowSafetyHistory] = useState(false);
  const [selectedRoom, setSelectedRoom] = useState<Room | null>(null);

  const activeDevices = devices.filter((device) => isActive(device.status)).length;
  const unassignedDevices = devices.filter((device) => device.roomId === null);
  const devicesById = new Map(devices.map((device) => [device.id, device]));
  const currentSelectedRoom = selectedRoom
    ? rooms.find((room) => room.id === selectedRoom.id) ?? selectedRoom
    : null;
  const selectedRoomDevices = currentSelectedRoom
    ? currentSelectedRoom.deviceIds
        .map((id) => devicesById.get(id))
        .filter((device): device is Device => device !== undefined)
    : [];
  const connectionIssue = error || refreshError;
  const currentDate = new Date();
  const dateTimeValue = `${currentDate.getFullYear()}-${String(currentDate.getMonth() + 1).padStart(2, "0")}-${String(currentDate.getDate()).padStart(2, "0")}`;
  const formattedDate = new Intl.DateTimeFormat(undefined, {
    weekday: "long",
    month: "long",
    day: "numeric",
    year: "numeric",
  }).format(currentDate);

  return (
    <div className="app-shell">
      <header className="topbar">
        <a className="brand" href="/" aria-label="Home dashboard">
          <span className="brand-mark" aria-hidden="true">⌂</span>
        </a>
        <div className="topbar-right">
          <span className="topbar-label">HOME OVERVIEW</span>
          <span
            className={`connection-indicator${connectionIssue ? " is-error" : ""}`}
            title={refreshError || error || undefined}
          >
            <span className="connection-dot" />
            {loading
              ? "Connecting"
              : error
                ? "Connection issue"
                : refreshError
                  ? "Sync issue"
                  : "Connected"}
          </span>
          <AiAutomationToggle
            enabled={automationEnabled}
            error={automationError}
            onChange={changeAutomation}
            pending={loading || automationPending}
          />
          <SettingsMenu
            appearance={appearance}
            nativeThemeError={nativeThemeError}
            onAppearanceChange={setAppearance}
            localTime={localTime}
            onTimeOverride={changeTimeOverride}
            aiPending={automationPending}
            aiError={automationError}
            allAiEnabled={automationEnabled}
            onChangeAllAi={changeAutomation}
            onEnableHeatingEverywhere={enableHeatingEverywhere}
            onEnableAllTypesEverywhere={enableAllTypesEverywhere}
            energyPricePerKwh={energyPricePerKwh}
            onEnergyPriceChange={updateEnergyPrice}
            timeError={timeError}
            timeOverride={timeOverride}
            timePending={timePending}
          />
        </div>
      </header>

      <main className="dashboard">
        <section className="overview-banner" aria-label="Home overview">
          <div className="overview-at-a-glance">
            <p className="eyebrow">YOUR SMART HOME</p>
            <time className="overview-date" dateTime={dateTimeValue}>
              {formattedDate}
            </time>
            <strong className="overview-time">{localTime}</strong>
            <span className="overview-outdoor">
              Outside <strong>{loading ? "—" : `${outdoorTemperature.toFixed(1)}°C`}</strong>
            </span>
          </div>
          <div className="overview-alerts">
            {!loading && !error ? (
              <SafetyAlerts
                alerts={safety.activeAlerts}
                events={safety.events}
                notificationsEnabled={safety.notificationsEnabled}
                notificationError={safety.notificationError}
                onAcknowledge={safety.acknowledge}
                onViewHistory={() => setShowSafetyHistory(true)}
                onDisableNotifications={safety.disableNotifications}
                onEnableNotifications={() => {
                  void safety.enableNotifications();
                }}
                rooms={rooms}
              />
            ) : (
              <div className="overview-safety-status">
                <strong>Home safety</strong>
                <span>{loading ? "Checking sensors…" : "Safety readings unavailable."}</span>
              </div>
            )}
          </div>
        </section>

        <section className="summary-grid" aria-label="Home summary">
          <article className="summary-card">
            <span className="summary-icon room-summary-icon">⌂</span>
            <div>
              <span className="summary-label">Rooms</span>
              <strong>{loading ? "—" : rooms.length}</strong>
            </div>
          </article>
          <article className="summary-card">
            <span className="summary-icon device-summary-icon">◇</span>
            <div>
              <span className="summary-label">Devices</span>
              <strong>{loading ? "—" : devices.length}</strong>
            </div>
          </article>
          <article className="summary-card">
            <span className="summary-icon active-summary-icon">✳</span>
            <div>
              <span className="summary-label">Active now</span>
              <strong>{loading ? "—" : activeDevices}</strong>
            </div>
          </article>
        </section>

        <section className="rooms-section">
          {refreshError && (
            <div className="sync-warning" role="status">
              <span>Showing the latest saved data; the home could not refresh.</span>
              <span>{refreshError}</span>
            </div>
          )}
          <div className="section-heading">
            <div>
              <p className="eyebrow">YOUR SPACE</p>
              <h2>Rooms</h2>
            </div>
            <div className="room-actions">
              <button
                className="refresh-button"
                disabled={loading || refreshing || Boolean(error)}
                onClick={refreshHome}
                type="button"
              >
                <span aria-hidden="true">↻</span>
                {refreshing ? "Refreshing…" : "Refresh"}
              </button>
              <button
                className="edit-rooms-button"
                disabled={loading || Boolean(error)}
                onClick={() => setEditingRooms(true)}
                type="button"
              >
                Edit rooms
              </button>
              {!loading && !error && (
                <span className="room-count">
                  {rooms.length} {rooms.length === 1 ? "room" : "rooms"}
                </span>
              )}
              <button
                className="add-device-button"
                disabled={loading || Boolean(error)}
                onClick={() => setAddingDevice(true)}
                title="Add a device; room assignment is optional"
                type="button"
              >
                <span aria-hidden="true">+</span>
                Add device
              </button>
            </div>
          </div>

          {error && (
            <div className="message-card error-card" role="alert">
              <div>
                <strong>We couldn’t reach your home.</strong>
                <p>{error}</p>
              </div>
              <button className="retry-button" onClick={retry} type="button">
                Try again
              </button>
            </div>
          )}

          {loading && (
            <div className="room-grid" aria-label="Loading rooms">
              {[0, 1, 2].map((item) => (
                <div className="room-card skeleton-card" key={item}>
                  <span className="skeleton skeleton-icon" />
                  <span className="skeleton skeleton-title" />
                  <span className="skeleton skeleton-line" />
                </div>
              ))}
            </div>
          )}

          {!loading && !error && rooms.length === 0 && (
            <div className="message-card empty-card">
              <span className="empty-icon">⌂</span>
              <div>
                <strong>No rooms yet</strong>
                <p>Add a room from Edit rooms, or keep devices unassigned.</p>
              </div>
            </div>
          )}

          {!loading && !error && rooms.length > 0 && (
            <div className="room-grid">
              {rooms.map((room) => {
                const roomDevices = room.deviceIds
                  .map((id) => devicesById.get(id))
                  .filter((device): device is Device => device !== undefined);
                return (
                  <RoomCard
                    devices={roomDevices}
                    heatingAiEnabled={heatingAiRoomIds.includes(room.id)}
                    lightingAiEnabled={lightingAiRoomIds.includes(room.id)}
                    key={room.id}
                    onSelectRoom={setSelectedRoom}
                    room={room}
                  />
                );
              })}
            </div>
          )}
          {!loading && !error && unassignedDevices.length > 0 && (
            <div className="unassigned-overview">
              <div>
                <strong>
                  {unassignedDevices.length} unassigned{" "}
                  {unassignedDevices.length === 1 ? "device" : "devices"}
                </strong>
                <p>They are safe and ready to be assigned from Edit rooms.</p>
              </div>
              <div className="unassigned-overview-devices">
                {unassignedDevices.map((device) => (
                  <span key={device.id}>{device.name}</span>
                ))}
              </div>
            </div>
          )}
        </section>
        <ScenesPanel
          localTime={localTime}
          onActivate={activateScene}
          onCapture={captureScene}
          onDelete={deleteScene}
          pending={loading}
          scenes={scenes}
        />
        <DemoScenarios
          activeScenario={activeDemoScenario}
          onChange={changeDemoScenario}
          pending={loading}
        />
      </main>

      {addingDevice && (
        <AddDeviceDialog
          onClose={() => setAddingDevice(false)}
          onCreate={addDevice}
          rooms={rooms}
        />
      )}
      {editingRooms && (
        <RoomEditorDialog
          devices={devices}
          onAddRoom={async (name) => {
            await addRoom(name);
          }}
          onClose={() => setEditingRooms(false)}
          onDeleteDevice={deleteDevice}
          onDeleteRoom={deleteRoom}
          onMoveDevice={async (deviceId, roomId) => {
            await moveDevice(deviceId, roomId);
          }}
          onRenameRoom={async (roomId, name) => {
            await renameRoom(roomId, name);
          }}
          onReorderRooms={reorderRooms}
          rooms={rooms}
        />
      )}
      {currentSelectedRoom && (
        <RoomDetailsDialog
          devices={selectedRoomDevices}
          onClose={() => setSelectedRoom(null)}
          onMoveDevice={async (deviceId, roomId) => {
            await moveDevice(deviceId, roomId);
          }}
          onDeleteDevice={deleteDevice}
          onUpdateDevice={async (deviceId, updates) => {
            await updateDeviceSettings(deviceId, updates);
          }}
          heatingAiEnabled={heatingAiRoomIds.includes(currentSelectedRoom.id)}
          lightingAiEnabled={lightingAiRoomIds.includes(currentSelectedRoom.id)}
          aiError={automationError}
          aiPending={automationPending}
          onChangeAi={(category, enabled) => {
            void changeRoomAutomation(
              currentSelectedRoom.id,
              category,
              enabled,
            );
          }}
          onHoldAi={(category, durationMinutes) => {
            void holdRoomAi(currentSelectedRoom.id, category, durationMinutes);
          }}
          heatingHoldUntil={heatingHoldUntilByRoom[currentSelectedRoom.id]}
          lightingHoldUntil={lightingHoldUntilByRoom[currentSelectedRoom.id]}
          localTime={localTime}
          outdoorTemperature={outdoorTemperature}
          energyPricePerKwh={energyPricePerKwh}
          room={currentSelectedRoom}
          rooms={rooms}
          safetyAlerts={safety.activeAlerts}
          safetyEvents={safety.events}
          onAcknowledgeSafetyAlert={safety.acknowledge}
          notificationsEnabled={safety.notificationsEnabled}
          notificationError={safety.notificationError}
          onEnableNotifications={() => {
            void safety.enableNotifications();
          }}
          onDisableNotifications={safety.disableNotifications}
        />
      )}
      {showSafetyHistory && (
        <SafetyHistoryDialog
          events={safety.events}
          onAcknowledge={safety.acknowledge}
          onClose={() => setShowSafetyHistory(false)}
        />
      )}
    </div>
  );
}

export default App;
