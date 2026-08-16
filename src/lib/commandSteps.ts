// A ServiceRow/SharedService "command" is stored as a single shell string,
// e.g. "git pull && npm i && npm run dev" (see launcher.rs's
// shell_command_for, which just appends it after `cd`). These helpers let
// the UI edit that string as an ordered list of steps without changing the
// underlying data model at all.

export function parseCommandSteps(command: string): string[] {
  const steps = command
    .split("&&")
    .map((s) => s.trim())
    .filter((s) => s.length > 0);
  return steps.length > 0 ? steps : [""];
}

export function joinCommandSteps(steps: string[]): string {
  return steps
    .map((s) => s.trim())
    .filter((s) => s.length > 0)
    .join(" && ");
}
