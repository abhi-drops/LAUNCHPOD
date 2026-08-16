import type { Project } from "../types";
import { getIcon } from "../lib/icons";

type Props = {
  project: Project;
  onOpen: () => void;
};

function ProjectCard({ project, onOpen }: Props) {
  const Icon = getIcon(project.icon.name);
  return (
    <button
      type="button"
      className="project-card"
      style={{ borderColor: project.color, backgroundColor: `${project.color}1A` }}
      onClick={onOpen}
    >
      {Icon && <Icon size={40} primaryColor={project.color} />}
      <span className="project-card-name">{project.name}</span>
    </button>
  );
}

export default ProjectCard;
