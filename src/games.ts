/*
 * Game definitions bundled from games/*.json. The backend will read the same files
 * (milestone M1); for now the window only lists them.
 */

export interface GameDefinition {
  id: string;
  name: string;
  verified: boolean;
  notes: { it: string; en: string };
}

const modules = import.meta.glob<GameDefinition>('../games/*.json', {
  eager: true,
  import: 'default',
});

export const GAMES: GameDefinition[] = Object.values(modules).sort((a, b) =>
  a.name.localeCompare(b.name),
);
