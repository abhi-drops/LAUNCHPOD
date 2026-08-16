import { useEffect, useState } from "react";
import "./App.css";
import type { Project, Settings, Theme } from "./types";
import { listProjects } from "./lib/projectStore";
import { loadSettings, saveSettings } from "./lib/settingsStore";
import { clearNodeProcesses } from "./lib/processes";
import ProjectGrid from "./components/ProjectGrid";
import ProjectLaunchModal from "./components/ProjectLaunchModal";
import ProjectEditorModal from "./components/ProjectEditorModal";
import SharedServiceBar from "./components/SharedServiceBar";

type ModalState =
  | { kind: "none" }
  | { kind: "launch"; project: Project }
  | { kind: "edit"; project: Project | null };

const EMPTY_SETTINGS: Settings = { theme: "system", sharedServices: [] };
const THEME_CYCLE: Theme[] = ["light", "dark", "system"];
const THEME_ICON: Record<Theme, string> = { light: "☀", dark: "☾", system: "◐" };

function App() {
  const [projects, setProjects] = useState<Project[]>([]);
  const [settings, setSettings] = useState<Settings>(EMPTY_SETTINGS);
  const [modal, setModal] = useState<ModalState>({ kind: "none" });
  const [clearing, setClearing] = useState(false);
  const [clearMessage, setClearMessage] = useState("");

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

  async function handleClearNodeProcesses() {
    setClearing(true);
    setClearMessage("");
    try {
      const paths = [...new Set(projects.flatMap((p) => p.services.map((s) => s.path)))];
      const killed = await clearNodeProcesses(paths);
      setClearMessage(`Killed ${killed} process${killed === 1 ? "" : "es"}.`);
    } finally {
      setClearing(false);
    }
  }

  return (
    <main className="dashboard">
      <header className="dashboard-header">
        <div className="dashboard-header-top">
          <h1 className="wordmark">LAUNCHPOD</h1>
          <button
            type="button"
            className="theme-toggle"
            onClick={cycleTheme}
            title={`Theme: ${settings.theme}`}
            aria-label={`Theme: ${settings.theme}`}
          >
            {THEME_ICON[settings.theme]}
          </button>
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
          <button type="button" onClick={handleClearNodeProcesses} disabled={clearing}>
            {clearing ? "Clearing…" : "Clear Node Processes"}
          </button>
          {clearMessage && <span className="status-rail-message">{clearMessage}</span>}
          <SharedServiceBar settings={settings} onSettingsChange={setSettings} />
        </div>
      </footer>
    </main>
  );
}

export default App;
