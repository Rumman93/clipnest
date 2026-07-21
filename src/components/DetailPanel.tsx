import { Copy, Pin, Plus, Sparkles, Trash2, X } from 'lucide-react';
import { useMemo, useState } from 'react';
import { convertFileSrc } from '@tauri-apps/api/core';
import type { ClipboardItem, TransformOperation } from '../types';

const transforms: Array<{ value: TransformOperation; label: string }> = [
  { value: 'uppercase', label: 'UPPERCASE' },
  { value: 'lowercase', label: 'lowercase' },
  { value: 'titlecase', label: 'Title Case' },
  { value: 'trim', label: 'Trim whitespace' },
  { value: 'remove-duplicate-lines', label: 'Remove duplicate lines' },
  { value: 'sort-lines', label: 'Sort lines' },
  { value: 'json-pretty', label: 'Pretty JSON' },
  { value: 'json-minify', label: 'Minify JSON' },
  { value: 'base64-encode', label: 'Base64 encode' },
  { value: 'base64-decode', label: 'Base64 decode' },
  { value: 'url-encode', label: 'URL encode' },
  { value: 'url-decode', label: 'URL decode' },
  { value: 'escape-json', label: 'Escape JSON string' },
  { value: 'unescape-json', label: 'Unescape JSON string' },
];

interface DetailPanelProps {
  item: ClipboardItem | null;
  onClose: () => void;
  onCopy: () => void;
  onPin: () => void;
  onDelete: () => void;
  onTag: (tag: string) => void;
  onRemoveTag: (tag: string) => void;
  onTransform: (operation: TransformOperation) => Promise<void>;
}

export function DetailPanel({ item, onClose, onCopy, onPin, onDelete, onTag, onRemoveTag, onTransform }: DetailPanelProps) {
  const [tag, setTag] = useState('');
  const [busy, setBusy] = useState(false);
  const imageUrl = useMemo(() => {
    if (!item?.binaryPath) return null;
    return convertFileSrc(item.binaryPath);
  }, [item?.binaryPath]);

  if (!item) {
    return (
      <section className="hidden w-[360px] shrink-0 border-l border-slate-200 bg-white/70 p-6 xl:block dark:border-slate-800 dark:bg-slate-950/60">
        <div className="grid h-full place-items-center text-center text-sm text-slate-400">
          <div><Sparkles className="mx-auto mb-3" /><p>Select a clip to inspect, tag, transform, or copy it.</p></div>
        </div>
      </section>
    );
  }

  const runTransform = async (operation: TransformOperation) => {
    setBusy(true);
    try { await onTransform(operation); } finally { setBusy(false); }
  };

  return (
    <section className="w-[380px] shrink-0 overflow-y-auto border-l border-slate-200 bg-white/90 p-5 dark:border-slate-800 dark:bg-slate-950/80">
      <div className="flex items-center justify-between">
        <div>
          <p className="text-xs font-bold uppercase tracking-wider text-slate-400">Clip details</p>
          <h2 className="mt-1 font-bold capitalize">{item.contentType}</h2>
        </div>
        <button className="icon-button" onClick={onClose}><X size={16} /></button>
      </div>

      <div className="mt-5 flex gap-2">
        <button className="primary-button flex-1" onClick={onCopy}><Copy size={15} /> Copy</button>
        <button className="secondary-button" onClick={onPin}><Pin size={15} className={item.isPinned ? 'fill-current' : ''} /></button>
        <button className="secondary-button text-rose-600" onClick={onDelete}><Trash2 size={15} /></button>
      </div>

      <div className="mt-5 rounded-2xl border border-slate-200 bg-slate-50 p-4 dark:border-slate-800 dark:bg-slate-900">
        {item.contentType === 'image' && imageUrl ? (
          <img src={imageUrl} alt="Clipboard preview" className="max-h-64 w-full rounded-xl object-contain" />
        ) : (
          <pre className="max-h-72 overflow-auto whitespace-pre-wrap break-words font-mono text-xs leading-5 text-slate-800 dark:text-slate-100">{item.contentText ?? item.preview}</pre>
        )}
      </div>

      <dl className="mt-5 grid grid-cols-[110px_1fr] gap-y-2 text-xs">
        <dt className="text-slate-400">Source app</dt><dd className="truncate">{item.sourceApp || 'Unknown'}</dd>
        <dt className="text-slate-400">Copied</dt><dd>{new Date(item.lastCopiedAt).toLocaleString()}</dd>
        <dt className="text-slate-400">Copy count</dt><dd>{item.copyCount}</dd>
        <dt className="text-slate-400">Sensitive</dt><dd>{item.isSensitive ? 'Yes' : 'No'}</dd>
        <dt className="text-slate-400">Encrypted</dt><dd>{item.isEncrypted ? 'Yes' : 'No'}</dd>
      </dl>

      <div className="mt-6">
        <h3 className="text-xs font-bold uppercase tracking-wider text-slate-400">Tags</h3>
        <div className="mt-2 flex flex-wrap gap-2">
          {item.tags.map((value) => (
            <button key={value} onClick={() => onRemoveTag(value)} className="rounded-lg bg-sky-50 px-2 py-1 text-xs text-sky-700 hover:bg-rose-50 hover:text-rose-700 dark:bg-sky-950 dark:text-sky-300">#{value} ×</button>
          ))}
        </div>
        <form className="mt-2 flex gap-2" onSubmit={(event) => { event.preventDefault(); const value = tag.trim(); if (value) { onTag(value); setTag(''); } }}>
          <input className="input flex-1" value={tag} onChange={(event) => setTag(event.target.value)} placeholder="Add tag" />
          <button className="secondary-button" type="submit"><Plus size={15} /></button>
        </form>
      </div>

      {item.contentText && (
        <div className="mt-6">
          <h3 className="text-xs font-bold uppercase tracking-wider text-slate-400">Transform and copy</h3>
          <div className="mt-2 grid grid-cols-2 gap-2">
            {transforms.map((transform) => (
              <button
                key={transform.value}
                type="button"
                disabled={busy}
                onClick={() => void runTransform(transform.value)}
                className="rounded-xl border border-slate-200 px-3 py-2 text-left text-xs font-medium transition hover:border-slate-400 hover:bg-slate-50 disabled:opacity-50 dark:border-slate-800 dark:hover:border-slate-600 dark:hover:bg-slate-900"
              >
                {transform.label}
              </button>
            ))}
          </div>
        </div>
      )}
    </section>
  );
}
