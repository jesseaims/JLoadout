import { locale, t } from './i18n';

/* Small pieces shared by the views. */

export const fileCount = (n: number) => (n === 1 ? t('1 file') : t('{n} file', { n }));
export const presetCount = (n: number) => (n === 1 ? t('1 preset') : t('{n} preset', { n }));

export function formatDate(ms: number) {
  return new Intl.DateTimeFormat(locale(), { dateStyle: 'medium', timeStyle: 'short' }).format(
    new Date(ms),
  );
}

// Line icons drawn on a 16px grid, stroked with the current text colour.
const ICONS = {
  arrow: 'M3 8h10M9 4l4 4-4 4',
  apply: 'M3 8.5l3 3 7-7',
  check: 'M3 8.5l3 3 7-7',
  plus: 'M8 3v10M3 8h10',
  rename: 'M3 13h3l7-7-3-3-7 7zM9 4l3 3',
  export: 'M8 10V2M5 5l3-3 3 3M3 10v3h10v-3',
  import: 'M8 2v8M5 7l3 3 3-3M3 10v3h10v-3',
  trash: 'M3 4.5h10M6.5 4.5V3h3v1.5M4.5 4.5l.7 8.5h5.6l.7-8.5',
  folder: 'M2 4.5h4l1.5 1.5H14v6.5H2z',
};

export type IconName = keyof typeof ICONS;

export function Icon({ name }: { name: IconName }) {
  return (
    <svg className="icon" viewBox="0 0 16 16" aria-hidden="true">
      <path d={ICONS[name]} />
    </svg>
  );
}
