import { invoke } from '@tauri-apps/api/core';

/* Typed wrappers of the backend commands (src-tauri/src/lib.rs). */

export interface GameView {
  id: string;
  name: string;
  verified: boolean;
  notes: { it: string; en: string };
  /** Settings folder of a game added by the user; null for built-in games. */
  folder: string | null;
  /** Where the settings are on this PC, if found. */
  location: string | null;
  detected: boolean;
  running: boolean;
  files: number;
  /** Presets saved by the user. */
  snapshots: number;
  last: number | null;
}

export interface SnapshotFile {
  root: string;
  path: string;
  sha256: string;
  size: number;
}

export interface Snapshot {
  id: string;
  game: string;
  created: number;
  kind: 'manual' | 'before_restore';
  name: string | null;
  note: string | null;
  files: SnapshotFile[];
  /** The files on disk are exactly these: applying it would change nothing. */
  in_use: boolean;
}

export interface RestoreOutcome {
  changed: string[];
  unchanged: number;
  backup: string | null;
}

export interface Imported {
  game: string;
  name: string;
  added: number;
  skipped: number;
}

export interface NewGame {
  name: string;
  folder: string;
  include: string;
  process: string;
}

/** A running game JLoadout does not know yet. */
export interface Candidate {
  name: string;
  process: string;
  path: string;
}

/** A folder that may hold a game's settings. */
export interface Suggestion {
  folder: string;
  files: number;
  modified: number | null;
  /** File patterns to propose; empty for all files. */
  include: string;
}

export const api = {
  games: () => invoke<GameView[]>('games_list'),
  snapshots: (game: string) => invoke<Snapshot[]>('snapshots_list', { game }),
  create: (game: string, name: string) =>
    invoke<Snapshot>('snapshot_create', { game, name: name.trim() || null }),
  rename: (game: string, id: string, name: string) =>
    invoke<Snapshot>('snapshot_rename', { game, id, name }),
  restore: (game: string, id: string) => invoke<RestoreOutcome>('snapshot_restore', { game, id }),
  undo: (game: string, backup: string) => invoke<RestoreOutcome>('snapshot_undo', { game, backup }),
  remove: (game: string, id: string) => invoke<void>('snapshot_delete', { game, id }),
  addGame: (game: NewGame) => invoke<string>('game_add', { ...game }),
  removeGame: (id: string) => invoke<void>('game_remove', { id }),
  openFolder: (game: string) => invoke<void>('open_folder', { game }),
  pickFolder: () => invoke<string | null>('pick_folder'),
  pickProgram: () => invoke<string | null>('pick_program'),
  /** All presets of the game when `ids` is empty. Resolves to the file name, or null. */
  exportPresets: (game: string, ids: string[]) =>
    invoke<string | null>('export_presets', { game, ids }),
  importPick: () => invoke<Imported | null>('import_pick'),
  importFile: (path: string) => invoke<Imported>('import_file', { path }),
  running: () => invoke<Candidate[]>('discover_running'),
  suggest: (game: Candidate) =>
    invoke<Suggestion[]>('discover_folders', { name: game.name, path: game.path }),
};
