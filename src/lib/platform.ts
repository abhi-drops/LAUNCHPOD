import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

export type Os = "macos" | "linux" | "windows";

export type PlatformInfo = {
  os: Os;
  // Linux only: the terminal auto-detect would pick right now.
  detectedTerminal: string | null;
  // Linux only: terminal names the Terminal setting accepts.
  knownTerminals: string[];
};

let cached: Promise<PlatformInfo> | null = null;

export function getPlatformInfo(): Promise<PlatformInfo> {
  cached ??= invoke<PlatformInfo>("get_platform_info");
  return cached;
}

// null until the backend has answered (a few ms); callers render the
// platform-neutral version in the meantime.
export function usePlatform(): PlatformInfo | null {
  const [info, setInfo] = useState<PlatformInfo | null>(null);
  useEffect(() => {
    getPlatformInfo().then(setInfo).catch(() => {});
  }, []);
  return info;
}

// Examples shown as placeholders in the shared-service command editor, using
// each OS's own service tooling.
export type ServiceExamples = { check: string; start: string; stop: string; restart: string };

export function serviceExamples(os: Os | undefined): ServiceExamples {
  switch (os) {
    case "windows":
      return {
        check: "e.g. Get-Process -Name nginx -ErrorAction Stop",
        start: "e.g. Start-Service nginx",
        stop: "e.g. Stop-Service nginx",
        restart: "e.g. Restart-Service nginx",
      };
    case "linux":
      return {
        check: "e.g. pgrep -x nginx",
        start: "e.g. pkexec systemctl start nginx",
        stop: "e.g. pkexec systemctl stop nginx",
        restart: "e.g. pkexec systemctl restart nginx",
      };
    default:
      return {
        check: "e.g. pgrep -x nginx",
        start: "e.g. brew services start nginx",
        stop: "e.g. brew services stop nginx",
        restart: "e.g. brew services restart nginx",
      };
  }
}
