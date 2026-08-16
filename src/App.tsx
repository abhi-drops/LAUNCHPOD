import { useEffect, useState } from "react";
import "./App.css";
import type { Project } from "./types";
import { listProjects } from "./lib/projectStore";
import ProjectEditorModal from "./components/ProjectEditorModal";

// TEMPORARY checkpoint-5 test harness: a bare project list + editor, enough
// to exercise CRUD end-to-end. Replaced by ProjectGrid/ProjectCard and the
// real dashboard in checkpoint 7.
function App() {
  const [projects, setProjects] = useState<Project[]>([]);
  const [editing, setEditing] = useState<Project | null | "new">(null);

  useEffect(() => {
    listProjects().then(setProjects);
  }, []);

  function handleSaved(project: Project) {
    setProjects((prev) => {
      const exists = prev.some((p) => p.id === project.id);
      return exists ? prev.map((p) => (p.id === project.id ? project : p)) : [...prev, project];
    });
  }

  return (
    <main className="container">
      <h1>LAUNCHPOD</h1>
      <button type="button" onClick={() => setEditing("new")}>
        + New Project
      </button>
      <ul style={{ listStyle: "none", padding: 0 }}>
        {projects.map((p) => (
          <li key={p.id}>
            <button type="button" onClick={() => setEditing(p)}>
              {p.name} ({p.services.length} services)
            </button>
          </li>
        ))}
      </ul>

      {editing !== null && (
        <ProjectEditorModal
          project={editing === "new" ? null : editing}
          onClose={() => setEditing(null)}
          onSaved={handleSaved}
        />
      )}
    </main>
  );
}

export default App;
