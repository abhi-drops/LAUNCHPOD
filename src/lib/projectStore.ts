import { invoke } from "@tauri-apps/api/core";
import type { Project } from "../types";

export function listProjects(): Promise<Project[]> {
  return invoke("list_projects");
}

export function saveProject(project: Project): Promise<void> {
  return invoke("save_project", { project });
}

export function deleteProject(id: string): Promise<void> {
  return invoke("delete_project", { id });
}
