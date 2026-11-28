export type OpenWith = "terminal" | "vscode";

export type ServiceRow = {
  id: string;
  name: string;
  path: string;
  command: string;
  openWith: OpenWith;
  enabled: boolean;
};

export type IconRef = {
  set: "lucide";
  name: string;
};

export type Project = {
  id: string;
  name: string;
  color: string;
  icon: IconRef;
  services: ServiceRow[];
  createdAt: string;
  updatedAt: string;
};

export type Theme = "light" | "dark" | "system";

export type SharedService = {
  id: string;
  name: string;
  checkCommand: string;
  startCommand: string;
  stopCommand: string;
  restartCommand: string;
};

export type Settings = {
  theme: Theme;
  sharedServices: SharedService[];
  // Linux only: "" = auto-detect, else a terminal name or command prefix.
  terminal: string;
};
