import {
  Archive,
  Braces,
  Code2,
  File,
  Image,
  LayoutTemplate,
  Link,
  LockKeyhole,
  Pin,
  Settings,
  Type,
} from 'lucide-react';
import type { ClipboardKind } from '../types';
import { classNames } from '../lib/format';

export type ViewFilter =
  | { id: string; kind?: ClipboardKind; pinnedOnly?: boolean; sensitiveOnly?: boolean }
  | { id: 'templates' };

const filters: Array<{ id: string; label: string; icon: typeof Archive; kind?: ClipboardKind; pinnedOnly?: boolean; sensitiveOnly?: boolean }> = [
  { id: 'all', label: 'All clips', icon: Archive },
  { id: 'pinned', label: 'Pinned', icon: Pin, pinnedOnly: true },
  { id: 'text', label: 'Text', icon: Type, kind: 'text' },
  { id: 'code', label: 'Code', icon: Code2, kind: 'code' },
  { id: 'json', label: 'JSON', icon: Braces, kind: 'json' },
  { id: 'links', label: 'Links', icon: Link, kind: 'link' },
  { id: 'images', label: 'Images', icon: Image, kind: 'image' },
  { id: 'files', label: 'Files', icon: File, kind: 'file' },
  { id: 'sensitive', label: 'Sensitive', icon: LockKeyhole, sensitiveOnly: true },
];

interface SidebarProps {
  active: string;
  onChange: (filter: ViewFilter) => void;
  onSettings: () => void;
  monitoring: boolean;
}

export function Sidebar({ active, onChange, onSettings, monitoring }: SidebarProps) {
  return (
    <aside className="flex h-full w-56 shrink-0 flex-col border-r border-slate-200 bg-white/80 p-3 backdrop-blur dark:border-slate-800 dark:bg-slate-950/70">
      <div className="mb-5 flex items-center gap-3 px-2 pt-1">
        <div className="grid h-10 w-10 place-items-center rounded-2xl bg-slate-950 text-white shadow-lg shadow-slate-950/20 dark:bg-white dark:text-slate-950">
          <span className="text-lg font-black">C</span>
        </div>
        <div>
          <h1 className="font-black tracking-tight">ClipNest</h1>
          <p className="text-xs text-slate-500">Private clipboard history</p>
        </div>
      </div>

      <nav className="space-y-1">
        {filters.map((filter) => {
          const Icon = filter.icon;
          return (
            <button
              key={filter.id}
              type="button"
              className={classNames(
                'group flex w-full items-center gap-3 rounded-xl px-3 py-2 text-left text-sm font-medium transition',
                active === filter.id
                  ? 'bg-slate-900 text-white shadow-sm dark:bg-white dark:text-slate-950'
                  : 'text-slate-600 hover:bg-slate-100 hover:text-slate-950 dark:text-slate-300 dark:hover:bg-slate-900 dark:hover:text-white',
              )}
              onClick={() => onChange(filter as ViewFilter)}
            >
              <Icon size={17} strokeWidth={2} />
              {filter.label}
            </button>
          );
        })}
        <button
          type="button"
          className={classNames(
            'group flex w-full items-center gap-3 rounded-xl px-3 py-2 text-left text-sm font-medium transition',
            active === 'templates'
              ? 'bg-slate-900 text-white shadow-sm dark:bg-white dark:text-slate-950'
              : 'text-slate-600 hover:bg-slate-100 hover:text-slate-950 dark:text-slate-300 dark:hover:bg-slate-900 dark:hover:text-white',
          )}
          onClick={() => onChange({ id: 'templates' })}
        >
          <LayoutTemplate size={17} />
          Templates
        </button>
      </nav>

      <div className="mt-auto space-y-3">
        <div className="rounded-xl border border-slate-200 bg-slate-50 p-3 dark:border-slate-800 dark:bg-slate-900">
          <div className="flex items-center gap-2 text-xs font-semibold">
            <span className={classNames('h-2 w-2 rounded-full', monitoring ? 'bg-emerald-500' : 'bg-amber-500')} />
            {monitoring ? 'Monitoring clipboard' : 'Monitoring paused'}
          </div>
          <p className="mt-1 text-[11px] leading-4 text-slate-500">Local-only. No account or telemetry.</p>
        </div>
        <button
          type="button"
          onClick={onSettings}
          className="flex w-full items-center gap-3 rounded-xl px-3 py-2 text-sm font-medium text-slate-600 transition hover:bg-slate-100 hover:text-slate-950 dark:text-slate-300 dark:hover:bg-slate-900 dark:hover:text-white"
        >
          <Settings size={17} />
          Settings
        </button>
      </div>
    </aside>
  );
}
