import { invoke } from "@tauri-apps/api/core";

export function clearNodeProcesses(projectPaths: string[]): Promise<number> {
  return invoke("clear_node_processes", { projectPaths });
}

export function clearIterm2(): Promise<number> {
  return invoke("clear_iterm2");
}

export function clearVscode(): Promise<number> {
  return invoke("clear_vscode");
}

export function flushRedisCache(): Promise<void> {
  return invoke("flush_redis_cache");
}
