import type { Project } from "../types";
import ProjectCard from "./ProjectCard";

type Props = {
  projects: Project[];
  onOpenProject: (project: Project) => void;
  onNewProject: () => void;
};

function ProjectGrid({ projects, onOpenProject, onNewProject }: Props) {
  return (
    <div className="project-grid">
      {projects.map((p) => (
        <ProjectCard key={p.id} project={p} onOpen={() => onOpenProject(p)} />
      ))}
      <button type="button" className="project-card project-card-new" onClick={onNewProject}>
        + New
      </button>
    </div>
  );
}

export default ProjectGrid;
