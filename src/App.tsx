import { useEffect, useState, type CSSProperties } from "react";
import { Toaster, toast } from "sonner";
import "./App.css";
import type { Project, Settings, Theme } from "./types";
import { listProjects } from "./lib/projectStore";
import { loadSettings, saveSettings } from "./lib/settingsStore";
import { clearNodeProcesses, clearTerminal, clearVscode, flushRedisCache } from "./lib/processes";
import { usePlatform } from "./lib/platform";
import ProjectGrid from "./components/ProjectGrid";
import ProjectLaunchModal from "./components/ProjectLaunchModal";
import ProjectEditorModal from "./components/ProjectEditorModal";
import SharedServiceBar from "./components/SharedServiceBar";
import AboutModal from "./components/AboutModal";
import TerminalSettingsModal from "./components/TerminalSettingsModal";
import rocketLogo from "./assets/rocket.png";

type ModalState =
  | { kind: "none" }
  | { kind: "launch"; project: Project }
  | { kind: "edit"; project: Project | null };

const EMPTY_SETTINGS: Settings = { theme: "system", sharedServices: [], terminal: "" };
const THEME_CYCLE: Theme[] = ["light", "dark", "system"];
const THEME_ICON: Record<Theme, string> = { light: "☀", dark: "☾", system: "◐" };

type QuickActionButtonProps<T> = {
  label: string;
  busyLabel: string;
  onRun: () => Promise<T>;
  formatMessage: (result: T) => string;
};

function QuickActionButton<T>({ label, busyLabel, onRun, formatMessage }: QuickActionButtonProps<T>) {
  const [busy, setBusy] = useState(false);

  async function handleClick() {
    setBusy(true);
    try {
      const result = await onRun();
      toast.success(formatMessage(result));
    } catch (e) {
      toast.error(`${label} failed`, { description: String(e) });
    } finally {
      setBusy(false);
    }
  }

  return (
    <button type="button" onClick={handleClick} disabled={busy}>
      {busy ? busyLabel : label}
    </button>
  );
}

function App() {
  const [projects, setProjects] = useState<Project[]>([]);
  const [settings, setSettings] = useState<Settings>(EMPTY_SETTINGS);
  const [modal, setModal] = useState<ModalState>({ kind: "none" });
  const [aboutOpen, setAboutOpen] = useState(false);
  const [terminalOpen, setTerminalOpen] = useState(false);
  const platform = usePlatform();

  useEffect(() => {
    listProjects().then(setProjects);
    loadSettings().then(setSettings);
  }, []);

  useEffect(() => {
    if (settings.theme === "system") {
      document.documentElement.removeAttribute("data-theme");
    } else {
      document.documentElement.setAttribute("data-theme", settings.theme);
    }
  }, [settings.theme]);

  function cycleTheme() {
    const next = THEME_CYCLE[(THEME_CYCLE.indexOf(settings.theme) + 1) % THEME_CYCLE.length];
    const updated: Settings = { ...settings, theme: next };
    setSettings(updated);
    saveSettings(updated);
  }

  function upsert(project: Project) {
    setProjects((prev) => {
      const exists = prev.some((p) => p.id === project.id);
      return exists ? prev.map((p) => (p.id === project.id ? project : p)) : [...prev, project];
    });
  }

  function remove(id: string) {
    setProjects((prev) => prev.filter((p) => p.id !== id));
  }

  return (
    <main className="dashboard">
      <Toaster
        theme={settings.theme}
        position="top-right"
        style={
          {
            "--normal-bg": "var(--panel)",
            "--normal-border": "var(--hairline)",
            "--normal-text": "var(--ink)",
            "--success-bg": "var(--panel)",
            "--success-border": "var(--launch)",
            "--success-text": "var(--ink)",
            "--error-bg": "var(--panel)",
            "--error-border": "var(--stop)",
            "--error-text": "var(--ink)",
            "--border-radius": "var(--radius-md)",
            fontFamily: "var(--font-ui)",
          } as CSSProperties
        }
      />
      <div className="top-right-controls">
        {platform?.os === "linux" && (
          <button
            type="button"
            className="corner-btn"
            onClick={() => setTerminalOpen(true)}
            title="Terminal settings"
            aria-label="Terminal settings"
          >
            &gt;_
          </button>
        )}
        <button
          type="button"
          className="corner-btn"
          onClick={() => setAboutOpen(true)}
          title="About LAUNCHPOD"
          aria-label="About LAUNCHPOD"
        >
          ⓘ
        </button>
        <button
          type="button"
          className="corner-btn"
          onClick={cycleTheme}
          title={`Theme: ${settings.theme}`}
          aria-label={`Theme: ${settings.theme}`}
        >
          {THEME_ICON[settings.theme]}
        </button>
      </div>

      {aboutOpen && <AboutModal onClose={() => setAboutOpen(false)} />}

      {terminalOpen && platform && (
        <TerminalSettingsModal
          platform={platform}
          value={settings.terminal}
          onSave={(terminal) => {
            const updated: Settings = { ...settings, terminal };
            setSettings(updated);
            saveSettings(updated);
          }}
          onClose={() => setTerminalOpen(false)}
        />
      )}

      <header className="dashboard-header">
        <div className="dashboard-brand">
          <img src={rocketLogo} alt="" className="dashboard-brand-logo" />
          <h1 className="wordmark">LAUNCHPOD</h1>
        </div>
        <p className="dashboard-tagline">Focus on development, not switching.</p>
      </header>

      <ProjectGrid
        projects={projects}
        onOpenProject={(project) => setModal({ kind: "launch", project })}
        onNewProject={() => setModal({ kind: "edit", project: null })}
      />

      {modal.kind === "launch" && (
        <ProjectLaunchModal
          project={modal.project}
          onClose={() => setModal({ kind: "none" })}
          onUpdated={upsert}
          onEdit={() => setModal({ kind: "edit", project: modal.project })}
        />
      )}

      {modal.kind === "edit" && (
        <ProjectEditorModal
          project={modal.project}
          onClose={() => setModal({ kind: "none" })}
          onSaved={upsert}
          onDeleted={remove}
        />
      )}

      <footer className="status-rail">
        <div className="status-rail-row">
          <QuickActionButton
            label="Clear Node Processes"
            busyLabel="Clearing…"
            onRun={() => {
              const paths = [...new Set(projects.flatMap((p) => p.services.map((s) => s.path)))];
              return clearNodeProcesses(paths);
            }}
            formatMessage={(killed) => `Killed ${killed} process${killed === 1 ? "" : "es"}.`}
          />
          <QuickActionButton
            label="Clear Terminal"
            busyLabel="Clearing…"
            onRun={clearTerminal}
            formatMessage={(count) => `Cleared ${count} terminal window${count === 1 ? "" : "s"}.`}
          />
          <QuickActionButton
            label="Clear VS Code"
            busyLabel="Clearing…"
            onRun={clearVscode}
            formatMessage={(count) => `Cleared ${count} VS Code window${count === 1 ? "" : "s"}.`}
          />
          <QuickActionButton
            label="Flush Redis Cache"
            busyLabel="Flushing…"
            onRun={flushRedisCache}
            formatMessage={() => "Redis cache flushed."}
          />
          <SharedServiceBar settings={settings} onSettingsChange={setSettings} />
        </div>
      </footer>
    </main>
  );
}

export default App;
