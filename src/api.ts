import { invoke } from '@tauri-apps/api/core';

/* Typed wrappers of the backend commands (src-tauri/src/lib.rs). */

export interface GameView {
  id: string;
  name: string;
  verified: boolean;
  notes: { it: string; en: string };
  detected: boolean;
  running: boolean;
  files: number;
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
}

export interface RestoreOutcome {
  changed: string[];
  unchanged: number;
  backup: string | null;
}

export const api = {
  games: () => invoke<GameView[]>('games_list'),
  snapshots: (game: string) => invoke<Snapshot[]>('snapshots_list', { game }),
  create: (game: string, name: string) =>
    invoke<Snapshot>('snapshot_create', { game, name: name.trim() || null }),
  restore: (game: string, id: string) => invoke<RestoreOutcome>('snapshot_restore', { game, id }),
  remove: (game: string, id: string) => invoke<void>('snapshot_delete', { game, id }),
};
