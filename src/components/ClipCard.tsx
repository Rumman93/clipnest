import { Braces, Code2, Copy, File, Image, Link, LockKeyhole, Pin, Trash2, Type } from 'lucide-react';
import { convertFileSrc } from '@tauri-apps/api/core';
import type { ClipboardItem } from '../types';
import { classNames, relativeTime } from '../lib/format';

const icons = {
  text: Type,
  code: Code2,
  json: Braces,
  link: Link,
  image: Image,
  file: File,
  html: Code2,
  rtf: Code2,
  unknown: Type,
};

interface ClipCardProps {
  item: ClipboardItem;
  selected: boolean;
  onSelect: () => void;
  onCopy: () => void;
  onPin: () => void;
  onDelete: () => void;
}

export function ClipCard({ item, selected, onSelect, onCopy, onPin, onDelete }: ClipCardProps) {
  const Icon = icons[item.contentType] ?? Type;
  const thumbnail = item.contentType === 'image' && item.binaryPath ? convertFileSrc(item.binaryPath) : null;
  return (
    <article
      className={classNames(
        'group relative cursor-pointer rounded-2xl border p-4 transition',
        selected
          ? 'border-slate-900 bg-white shadow-lg shadow-slate-900/8 dark:border-slate-100 dark:bg-slate-900'
          : 'border-slate-200 bg-white/80 hover:-translate-y-0.5 hover:border-slate-300 hover:shadow-md dark:border-slate-800 dark:bg-slate-900/70 dark:hover:border-slate-700',
      )}
      onClick={onSelect}
    >
      <div className="flex items-start gap-3">
        <div className="grid h-9 w-9 shrink-0 place-items-center rounded-xl bg-slate-100 text-slate-700 dark:bg-slate-800 dark:text-slate-200">
          {item.isSensitive ? <LockKeyhole size={16} /> : <Icon size={16} />}
        </div>
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-2">
            <span className="rounded-full bg-slate-100 px-2 py-0.5 text-[10px] font-bold uppercase tracking-wider text-slate-500 dark:bg-slate-800 dark:text-slate-300">
              {item.contentType}
            </span>
            {item.isPinned && <Pin size={12} className="fill-current" />}
            {item.copyCount > 1 && <span className="text-[10px] text-slate-400">×{item.copyCount}</span>}
          </div>
          {thumbnail ? (
            <img src={thumbnail} alt="Clipboard thumbnail" className="mt-2 h-24 w-full rounded-xl bg-slate-50 object-contain dark:bg-slate-950" />
          ) : (
            <p className="mt-2 line-clamp-3 whitespace-pre-wrap break-words text-sm leading-5 text-slate-800 dark:text-slate-100">
              {item.preview || 'Binary clipboard item'}
            </p>
          )}
          <div className="mt-3 flex items-center gap-2 text-[11px] text-slate-400">
            <span>{relativeTime(item.lastCopiedAt)}</span>
            {item.sourceApp && <><span>•</span><span className="truncate">{item.sourceApp}</span></>}
          </div>
          {item.tags.length > 0 && (
            <div className="mt-2 flex flex-wrap gap-1">
              {item.tags.map((tag) => (
                <span key={tag} className="rounded-md bg-sky-50 px-1.5 py-0.5 text-[10px] font-medium text-sky-700 dark:bg-sky-950 dark:text-sky-300">#{tag}</span>
              ))}
            </div>
          )}
        </div>
      </div>
      <div className="absolute right-2 top-2 flex translate-y-1 gap-1 opacity-0 transition group-hover:translate-y-0 group-hover:opacity-100">
        <button className="icon-button" title="Copy" onClick={(event) => { event.stopPropagation(); onCopy(); }}><Copy size={14} /></button>
        <button className="icon-button" title="Pin" onClick={(event) => { event.stopPropagation(); onPin(); }}><Pin size={14} /></button>
        <button className="icon-button danger" title="Delete" onClick={(event) => { event.stopPropagation(); onDelete(); }}><Trash2 size={14} /></button>
      </div>
    </article>
  );
}
