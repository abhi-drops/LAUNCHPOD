import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { Settings, SharedService } from "../types";
import { saveSettings } from "../lib/settingsStore";
import CommandField from "./CommandField";
import { serviceExamples, usePlatform } from "../lib/platform";

const POLL_INTERVAL_MS = 5000;

type Props = {
  settings: Settings;
  onSettingsChange: (settings: Settings) => void;
};

function emptyService(): SharedService {
  return {
    id: crypto.randomUUID(),
    name: "",
    checkCommand: "",
    startCommand: "",
    stopCommand: "",
    restartCommand: "",
  };
}

function SharedServiceBar({ settings, onSettingsChange }: Props) {
  const [statuses, setStatuses] = useState<Record<string, boolean>>({});
  const [openId, setOpenId] = useState<string | null>(null);
  const [adding, setAdding] = useState<SharedService | null>(null);
  const examples = serviceExamples(usePlatform()?.os);

  useEffect(() => {
    let cancelled = false;

    async function poll() {
      const entries = await Promise.all(
        settings.sharedServices.map(async (s) => {
          const running = await invoke<boolean>("check_service_status", {
            checkCommand: s.checkCommand,
          });
          return [s.id, running] as const;
        }),
      );
      if (!cancelled) setStatuses(Object.fromEntries(entries));
    }

    poll();
    const interval = setInterval(poll, POLL_INTERVAL_MS);
    return () => {
      cancelled = true;
      clearInterval(interval);
    };
  }, [settings.sharedServices]);

  async function runAction(service: SharedService, command: string) {
    if (!command) return;
    await invoke("run_service_action", { command });
    const running = await invoke<boolean>("check_service_status", {
      checkCommand: service.checkCommand,
    });
    setStatuses((prev) => ({ ...prev, [service.id]: running }));
  }

  async function persistServices(next: SharedService[]) {
    const updated: Settings = { ...settings, sharedServices: next };
    await saveSettings(updated);
    onSettingsChange(updated);
  }

  function saveNewService() {
    if (!adding || !adding.name) return;
    persistServices([...settings.sharedServices, adding]);
    setAdding(null);
  }

  function deleteService(id: string) {
    persistServices(settings.sharedServices.filter((s) => s.id !== id));
    setOpenId(null);
  }

  return (
    <div className="shared-service-bar">
      {settings.sharedServices.map((s) => (
        <div key={s.id} className="shared-service-pill">
          <button type="button" onClick={() => setOpenId(openId === s.id ? null : s.id)}>
            <span className={statuses[s.id] ? "status-dot online" : "status-dot offline"} />
            {s.name}
          </button>
          {openId === s.id && (
            <div className="shared-service-dropdown">
              <button type="button" onClick={() => runAction(s, s.startCommand)}>
                Start
              </button>
              <button type="button" onClick={() => runAction(s, s.stopCommand)}>
                Stop
              </button>
              <button type="button" onClick={() => runAction(s, s.restartCommand)}>
                Restart
              </button>
              <button type="button" onClick={() => deleteService(s.id)}>
                Delete
              </button>
            </div>
          )}
        </div>
      ))}

      {adding ? (
        <div className="shared-service-add-form">
          <input
            placeholder="Name"
            value={adding.name}
            onChange={(e) => setAdding({ ...adding, name: e.currentTarget.value })}
          />
          <CommandField
            label="Check command"
            value={adding.checkCommand}
            onChange={(checkCommand) => setAdding({ ...adding, checkCommand })}
            placeholder="Check command"
            stepPlaceholder={examples.check}
          />
          <CommandField
            label="Start command"
            value={adding.startCommand}
            onChange={(startCommand) => setAdding({ ...adding, startCommand })}
            placeholder="Start command"
            stepPlaceholder={examples.start}
          />
          <CommandField
            label="Stop command"
            value={adding.stopCommand}
            onChange={(stopCommand) => setAdding({ ...adding, stopCommand })}
            placeholder="Stop command"
            stepPlaceholder={examples.stop}
          />
          <CommandField
            label="Restart command"
            value={adding.restartCommand}
            onChange={(restartCommand) => setAdding({ ...adding, restartCommand })}
            placeholder="Restart command"
            stepPlaceholder={examples.restart}
          />
          <button type="button" onClick={saveNewService} disabled={!adding.name}>
            Add
          </button>
          <button type="button" onClick={() => setAdding(null)}>
            Cancel
          </button>
        </div>
      ) : (
        <button
          type="button"
          className="shared-service-pill-new"
          onClick={() => setAdding(emptyService())}
        >
          +
        </button>
      )}
    </div>
  );
}

export default SharedServiceBar;
