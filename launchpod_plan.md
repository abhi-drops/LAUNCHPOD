# LAUNCHPOD — a general, user-configurable project launcher (macOS, Tauri + React)

> Planning only — no implementation yet. Repo location not yet decided;
> candidates are `Dock_Luncher/launchpod/` (sibling to dock-launcher) or a
> new top-level folder — pick either when implementation starts, nothing
> here depends on which.

## Context

`dock-launcher` (shipped) hardcodes one project — DOCK — with a fixed list of
6 repos baked into `services.ts`. The user wants to generalize this into
**LAUNCHPOD**: a standalone app (separate codebase, unrelated to
dock-launcher's repo) where *any number of projects* can be added, edited,
and launched entirely through the UI — no hardcoded service lists, no source
edits to add a repo.

Each project is represented by a user-picked **animated icon** (from
[gorkem-bwl/animated-icons](https://github.com/gorkem-bwl/animated-icons)) and
a user-picked color, shown as a card on a dashboard (per the hand-drawn
wireframe supplied). Clicking a card opens that project's launch table —
enable/disable rows, toggle Terminal vs VS Code per row, launch. A gear icon
opens full config for that project: paths, launch commands (`git pull`,
`npm run dev`, or anything else), all editable from the UI. A bottom status
rail shows shared background services (nginx / vpn / redis-style) with live
status dots and start/stop/restart, plus a "clear all node processes"
control.

This reuses the **proven, verified engine** from dock-launcher — iTerm2
AppleScript injection, the dynamic-profile tab-naming trick, VS Code
`-n --new-window` launching, JSON persistence via `app_config_dir()`. See
`Dock_Luncher/NOTES.md` for the exact gotchas already solved (iTerm's
scriptable name is `"iTerm"` not `"iTerm2"`, AppleScript's `set name` doesn't
stick without the Dynamic Profile, etc.) — reuse that knowledge verbatim
rather than rediscovering it. LAUNCHPOD's Rust layer is that engine made
generic (paths/commands come from user config instead of a hardcoded array)
plus new pieces: project CRUD, a folder picker, icon/color picker data,
shared-service process control, and node-process cleanup.

## Decisions locked in with the user

1. **Separate app/repo**, not a fork of dock-launcher. DOCK itself just
   becomes the first project the user manually adds after first launch.
2. **Everything about a project is user-configurable from the UI**: per
   service row — name, absolute path (native folder picker, not typed by
   hand), a **freeform launch command** (not a fixed `git pull && npm i &&
   npm run dev` — user types whatever they want, or leaves it blank to just
   `cd`), an Open With toggle (Terminal / VS Code — click to flip, more
   compact than the old radio pair), and an enabled checkbox.
3. **Shared services** (nginx, vpn, redis, ...) each get a status dot
   (green/red) plus Start / Stop / Restart, driven by shell commands the user
   configures per service — not hardcoded to specific tools, so the bar isn't
   locked to exactly nginx/vpn/redis.
4. **New project flow**: GUI form — name, icon picker (animated-icons,
   searchable grid), color picker, then the same service-row table editor
   used for editing. One JSON file per project on disk.
5. **Icons**: `@animated-color-icons/lucide-react` — the largest of the three
   sets in the animated-icons repo (~1,933 icons, one consistent visual
   style, vs. mixing Lucide+Heroicons+Iconoir which would look inconsistent
   card-to-card). CSS-hover-animated React components, no Framer
   Motion/JS animation runtime. Usage: `<Icon size={n} primaryColor={hex} />`
   — the color picker's output feeds straight into `primaryColor`.

## Design (per /frontend-design)

**Grounding**: this isn't a marketing page — it's a small utility window
(~460px, opened many times a day) for jumping into a project. The user's own
wireframe already commits to a hand-drawn, sketched aesthetic (hand-lettered
"LAUNCHPOD" wordmark, doodled car icon, rough-rectangle cards) — that's a
real point of view given in the brief itself, not a generic AI-design
default, so the plan leans into it fully rather than reaching for
cream+serif, dark+neon, or broadsheet defaults.

**Color tokens** (light):
```css
--canvas: #F7F3EA;      /* warm paper cream, app base */
--panel:  #FFFFFF;      /* cards/modals, lifted off canvas */
--ink:    #232323;
--ink-muted: #8A8577;
--launch: #3FA34D;      /* primary action — same green as dock-launcher's
                            Launch button, muscle-memory consistency */
--stop:   #D64545;      /* destructive action / offline status dot */
--hairline: #DEDACD;    /* borders, dividers, card outline */
```

**Color tokens** (dark, via the existing light/dark toggle from the mockup):
```css
--canvas: #1C1B18;
--panel:  #262420;
--ink:    #EDE9DD;
--ink-muted: #8D8878;
--hairline: #38352E;
/* --launch / --stop unchanged in both modes for recognizability */
```

Per-project color is fully user-chosen — curated palette below + custom hex
input — the app chrome stays neutral on purpose so project colors are the
only saturated thing on screen:
```
#3FA34D (green)  #2F8FD8 (blue)   #D6873F (amber)  #D64545 (red)
#8A5FD6 (violet) #3FBFB0 (teal)   #D63F8E (pink)   #6B7280 (slate)
#C9A227 (gold)   #4F6BD6 (indigo) #7FA83F (olive)  #D65F3F (rust)
#3FA3A3 (cyan)   #A83F6B (maroon)
```

**Type**: `Kalam` (hand-lettered, Google Font) for the wordmark and project
names only — echoes the mockup's hand-drawn logo, used sparingly, never for
body/UI text. `Inter` for all interface text (buttons, labels, table cells).
`JetBrains Mono` for paths, commands, and the status log. Self-host all three
via `@fontsource/kalam`, `@fontsource/inter`, `@fontsource/jetbrains-mono`
(offline-friendly — no runtime CDN calls, matches a native app's offline
expectations).

**Layout**:
```
┌─────────────────────────────────────────────┐
│ LAUNCHPOD                [+ new] [☾] [⚙]     │  Kalam wordmark, Inter tagline
│ Focus on development, not switching.         │
├─────────────────────────────────────────────┤
│  ┌────────┐  ┌────────┐  ┌────────┐          │  wrapping card grid,
│  │ [icon] │  │ [icon] │  │ [icon] │  ...      │  ~140x140, color-washed,
│  │  name  │  │  name  │  │  name  │           │  Kalam name under icon
│  └────────┘  └────────┘  └────────┘          │
├─────────────────────────────────────────────┤
│ [clear node processes]  ●nginx▾ ●vpn▾ ●redis▾ │  bottom status rail
└─────────────────────────────────────────────┘
```
Project modal (card click): panel tinted with that project's color at low
opacity, header repeats icon+name, body is the editable service table (name,
path, command, openWith toggle, enabled checkbox), footer "Reset to
Defaults" (ghost button) + "Launch" (solid `--launch`) — matches the second
wireframe screen closely. New/Edit project modal reuses the same shell with
an icon/color picker step prepended to the service table.

**Signature**: each project's icon animates on hover (package default), and
additionally during an in-flight launch — the icon plays its animation while
`open_in_iterm`/`open_in_vscode` are running, settling once done. It's the
one moving, colorful thing against an otherwise calm ink-on-paper interface,
and it turns the animated-icons requirement into real launch feedback (which
dock-launcher's plain status log doesn't have) rather than pure decoration.

## Data model

One JSON file per project under `app_config_dir()/projects/<id>.json`:

```ts
type Project = {
  id: string;                  // uuid v4, also the filename (<id>.json)
  name: string;
  color: string;                // hex, e.g. "#3FA34D"
  icon: { set: "lucide"; name: string }; // set fixed for v1; keeps schema
                                          // open for heroicons/iconoir later
  services: ServiceRow[];
  createdAt: string;             // ISO 8601
  updatedAt: string;
};

type ServiceRow = {
  id: string;                   // uuid v4
  name: string;
  path: string;                  // absolute folder path
  command: string;                // freeform shell command run after `cd`;
                                   // "" = just cd, no dev server started
  openWith: "terminal" | "vscode";
  enabled: boolean;               // included by default when the project's
                                   // launch modal opens
};
```

`app_config_dir()/settings.json`:

```ts
type Settings = {
  theme: "light" | "dark" | "system";
  sharedServices: SharedService[];
};

type SharedService = {
  id: string;
  name: string;
  checkCommand: string;     // run via `sh -c`; exit 0 = running
  startCommand: string;
  stopCommand: string;
  restartCommand: string;
};
```

Seed `settings.json` on first run with nginx/vpn/redis-shaped entries using
sensible default check commands (e.g. `checkCommand: "pgrep -x nginx"`) that
the user can edit or delete — not hardcoded into the app, just a friendly
starting point mirroring the wireframe.

## New Tauri capability needed: native folder picker

dock-launcher never needed a file/dialog plugin (paths were hardcoded).
LAUNCHPOD's "browse for repo path" requires the **dialog plugin**, which is
the one place this app's `capabilities/default.json` differs from
dock-launcher's minimal `["core:default", "opener:default"]`:

1. `cargo add tauri-plugin-dialog` (in `src-tauri/`)
2. `npm install @tauri-apps/plugin-dialog`
3. Register in `src-tauri/src/lib.rs`: `.plugin(tauri_plugin_dialog::init())`
4. Add `"dialog:default"` (or the narrower `"dialog:allow-open"`) to
   `src-tauri/capabilities/default.json`'s `permissions` array.
5. From React: `import { open } from "@tauri-apps/plugin-dialog"; const dir =
   await open({ directory: true });` — no custom Rust command needed for
   this part, the JS plugin API talks straight to the native picker.

Everything else (iTerm/VS Code launching, project/settings storage, shared
service checks, node cleanup) stays in the same "shell out from inside a
`#[tauri::command]`, no plugin permissions needed" style dock-launcher used,
to keep the beginner-friendly surface area small.

## Rust layer (`src-tauri/src/`)

- **`project_store.rs`**
  - `list_projects() -> Result<Vec<Project>, String>` — read+parse every
    `*.json` in `projects/`.
  - `save_project(project: Project) -> Result<(), String>` — write
    `projects/<id>.json` (create dir if missing), same pattern as
    dock-launcher's `storage.rs::save_selections`.
  - `delete_project(id: String) -> Result<(), String>`.
- **`settings_store.rs`** — `load_settings() -> Result<Settings, String>`
  (seed defaults if `settings.json` doesn't exist yet), `save_settings`.
- **`launcher.rs`** — ported near-verbatim from dock-launcher's
  `src-tauri/src/launcher.rs`:
  - Same `DYNAMIC_PROFILE_JSON` + `ensure_dynamic_profile()` (Dynamic
    Profile with `"Title Components": ["Session Name"]`).
  - Same `escape_for_applescript`, `run_osascript`.
  - `open_in_iterm(services: Vec<TerminalService>)` — identical
    AppleScript-building loop (`tell application "iTerm"`, `create window
    with profile "DOCK Launcher"` / `create tab with profile ...`). Only
    change: `shell_command_for()` now uses
    `format!("{set_title}; cd '{path}' && {command}")` when `command` is
    non-empty, or just `cd '{path}'` when blank — `command` comes straight
    from `ServiceRow.command`, no more `pull_and_run: bool` branch.
  - `open_in_vscode(path: String)` — identical
    `open -n -a "Visual Studio Code" --args --new-window <path>`.
- **`shared_services.rs`**
  - `check_service_status(check_command: String) -> bool` — `sh -c
    <check_command>`, `true` iff exit code 0.
  - `run_service_action(command: String) -> Result<(), String>` — `sh -c
    <command>` for start/stop/restart, surfaces stderr on failure.
- **`process_cleanup.rs`**
  - `clear_node_processes(project_paths: Vec<String>) -> Result<u32, String>`.

  **Design note** (why this isn't simple PID tracking): dock-launcher's
  terminal services run via AppleScript text injected into an iTerm shell,
  not as direct children of the Tauri process, so Rust never holds a real
  PID for `npm run dev` the way it would with `Command::spawn`. True
  "kill only what we launched" tracking isn't available through this
  architecture. The safe middle ground implemented here: enumerate
  `node`/`npm` processes via `ps -eo pid,command`, and for each PID check
  (via `lsof -p <pid> | grep cwd`, or by matching a configured project path
  as a substring of the process's command line) whether it's running under
  one of the paths from the user's saved projects — kill only matches
  (`SIGTERM`, `SIGKILL` fallback after a short wait). This scopes "clear" to
  projects LAUNCHPOD actually knows about instead of a blanket `pkill node`
  that could kill unrelated processes elsewhere on the machine. Returns the
  count killed so the UI can report e.g. "Killed 3 processes."

`lib.rs` registers all of the above via `tauri::generate_handler![...]`,
same as dock-launcher's.

## Frontend (`src/`)

```
src/
  types.ts                     Project, ServiceRow, Settings, SharedService
  lib/
    projectStore.ts            invoke() wrappers: list/save/delete project
    settingsStore.ts           invoke() wrappers: load/save settings
    icons.ts                   name list + lookup from the icon package
    processes.ts                invoke() wrapper: clearNodeProcesses
  components/
    ProjectGrid.tsx             renders ProjectCard per project + "+" tile
    ProjectCard.tsx              color wash, animated icon, Kalam name
    ProjectLaunchModal.tsx       launch-time table for one project:
                                  enabled / openWith-toggle / row, Reset,
                                  Launch (mirrors dock-launcher's handleLaunch
                                  logic, but reads ServiceRow.command instead
                                  of a fixed pull-and-run string)
    ProjectEditorModal.tsx       create/edit: name field, IconPicker,
                                  ColorSwatchPicker, ServiceRowEditor table
    ServiceRowEditor.tsx         one editable row: name, path (folder-picker
                                  button), command (text input), openWith
                                  toggle, enabled checkbox, delete-row button
    IconPicker.tsx               search input + virtualized/paginated grid
                                  over ~1,933 icons (see note below)
    ColorSwatchPicker.tsx        14 preset swatches + custom hex input
    SharedServiceBar.tsx         status pill (dot + name) per SharedService,
                                  dropdown with Start/Stop/Restart, polls
                                  check_service_status on an interval
  App.tsx                       top bar + grid + bottom bar, modal state
  styles/
    tokens.css                   CSS custom properties from the Design
                                  section, swapped via prefers-color-scheme
                                  + a manual [data-theme] override
```

**IconPicker implementation note**: `@animated-color-icons/lucide-react`
exports ~1,933 named components. `import * as Icons from
"@animated-color-icons/lucide-react"` gives an object whose keys are icon
names — build the picker's list from `Object.keys(Icons)` once at module
load. At that count, render a plain windowed/paginated grid (e.g. show 60 at
a time + "load more" on scroll, or a simple `react-window` grid) rather than
mounting all ~1,933 animated components at once, since each is a live
component with its own CSS animation state — mounting all of them
simultaneously would be wasteful even though nothing is actively animating
until hovered.

New dependencies vs. dock-launcher: `@animated-color-icons/lucide-react`,
`@tauri-apps/plugin-dialog` (+ `tauri-plugin-dialog` crate), `@fontsource/kalam`,
`@fontsource/inter`, `@fontsource/jetbrains-mono`, `uuid` (for `id` generation
client-side, or generate IDs in Rust with the `uuid` crate — either is fine,
pick one to avoid two ID-generation code paths).

## Suggested build order (for when implementation starts)

1. Scaffold (`npm create tauri-app@latest`, React+TS+Vite) — no new toolchain
   bring-up needed, Rust/cargo/iTerm2 are already installed from
   dock-launcher.
2. Port `launcher.rs` from dock-launcher verbatim, generalize
   `shell_command_for` to use `ServiceRow.command`. Verify iTerm/VS Code
   launching still works with a couple of hand-written test rows before
   building any UI around it (fastest way to catch AppleScript regressions
   early).
3. `project_store.rs` + `settings_store.rs`, verify via a temporary hardcoded
   `Project` value round-tripping to disk and back.
4. Dialog plugin wiring (folder picker) — verify it returns a real path
   before building `ServiceRowEditor` around it.
5. `ProjectEditorModal` + `ServiceRowEditor` (create/edit a project, no icon
   picker yet — hardcode one icon temporarily) so project CRUD is testable
   end-to-end.
6. `IconPicker` + `ColorSwatchPicker`, wire into the editor.
7. `ProjectGrid` + `ProjectCard` + `ProjectLaunchModal` — the actual
   dashboard and launch flow.
8. `shared_services.rs` + `SharedServiceBar` (status polling + actions).
9. `process_cleanup.rs` + the Clear Node Processes button.
10. Theme tokens/dark-mode pass, then icon-animates-during-launch polish.

## Verification

1. `npm run tauri dev` opens to an empty state with a "New Project" CTA (no
   hardcoded projects).
2. Create a project: pick an icon + color, add 2 rows with different
   commands and openWith values, save → confirm `projects/<id>.json` is
   written correctly and a matching card renders (color wash, animated icon,
   Kalam name).
3. Click the card → launch table matches saved rows; flip an openWith
   toggle, hit Launch → confirm iTerm2 opens tabs running each row's exact
   command (reusing the verified AppleScript path) and VS Code rows open as
   separate windows.
4. Edit the project via its gear icon, change a path/command, relaunch →
   confirm the updated command runs.
5. Add a shared service (e.g. nginx) with real check/start/stop commands →
   confirm the status dot reflects actual process state and the actions
   work.
6. Start a real `npm run dev` under one configured project path and a
   separate unrelated node process elsewhere → run Clear Node Processes →
   confirm only the configured one is killed.
7. Toggle dark/light → tokens swap correctly across canvas/cards/modals.
8. Delete a project → JSON file removed, card disappears.
