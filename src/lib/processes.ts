import { invoke } from "@tauri-apps/api/core";

export function clearNodeProcesses(projectPaths: string[]): Promise<number> {
  return invoke("clear_node_processes", { projectPaths });
}
