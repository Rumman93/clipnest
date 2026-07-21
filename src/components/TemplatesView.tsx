import { Copy, Plus, Save, Trash2 } from 'lucide-react';
import { useEffect, useMemo, useState } from 'react';
import type { Template } from '../types';

interface TemplatesViewProps {
  templates: Template[];
  onSave: (id: number | null, name: string, body: string) => Promise<void>;
  onDelete: (id: number) => Promise<void>;
  onRender: (id: number, values: Record<string, string>) => Promise<void>;
}

function variables(body: string): string[] {
  return [...new Set(Array.from(body.matchAll(/{{\s*([\w.-]+)\s*}}/g), (match) => match[1]))];
}

export function TemplatesView({ templates, onSave, onDelete, onRender }: TemplatesViewProps) {
  const [selectedId, setSelectedId] = useState<number | null>(templates[0]?.id ?? null);
  const selected = templates.find((template) => template.id === selectedId) ?? null;
  const [name, setName] = useState(selected?.name ?? '');
  const [body, setBody] = useState(selected?.body ?? '');
  const [values, setValues] = useState<Record<string, string>>({});
  const vars = useMemo(() => variables(body), [body]);

  useEffect(() => {
    setName(selected?.name ?? '');
    setBody(selected?.body ?? '');
    setValues({});
  }, [selectedId, selected]);

  return (
    <div className="flex h-full min-h-0">
      <aside className="w-64 shrink-0 overflow-y-auto border-r border-slate-200 p-4 dark:border-slate-800">
        <button className="primary-button w-full" onClick={() => setSelectedId(null)}><Plus size={15} /> New template</button>
        <div className="mt-4 space-y-2">
          {templates.map((template) => (
            <button key={template.id} onClick={() => setSelectedId(template.id)} className={`w-full rounded-xl border p-3 text-left transition ${selectedId === template.id ? 'border-slate-900 bg-white shadow dark:border-white dark:bg-slate-900' : 'border-slate-200 hover:border-slate-400 dark:border-slate-800'}`}>
              <b className="block truncate text-sm">{template.name}</b>
              <span className="mt-1 line-clamp-2 text-xs text-slate-500">{template.body}</span>
            </button>
          ))}
        </div>
      </aside>
      <main className="min-w-0 flex-1 overflow-y-auto p-6">
        <div className="mx-auto max-w-3xl">
          <div className="flex items-center justify-between">
            <div><p className="text-xs font-bold uppercase tracking-wider text-slate-400">Reusable snippets</p><h2 className="mt-1 text-2xl font-black">{selected ? 'Edit template' : 'New template'}</h2></div>
            {selected && <button className="secondary-button text-rose-600" onClick={() => void onDelete(selected.id)}><Trash2 size={15} /> Delete</button>}
          </div>
          <div className="mt-6 space-y-4">
            <label><span className="label">Name</span><input className="input mt-1 w-full" value={name} onChange={(e) => setName(e.target.value)} placeholder="Customer reply" /></label>
            <label><span className="label">Template body</span><textarea className="input mt-1 min-h-56 w-full font-mono text-sm" value={body} onChange={(e) => setBody(e.target.value)} placeholder={'Hello {{name}},\n\nThank you for contacting us about {{subject}}.'} /></label>
            <button className="primary-button" disabled={!name.trim() || !body.trim()} onClick={() => void onSave(selected?.id ?? null, name, body)}><Save size={15} /> Save template</button>
          </div>

          {selected && vars.length > 0 && (
            <div className="mt-8 rounded-2xl border border-slate-200 p-5 dark:border-slate-800">
              <h3 className="font-bold">Fill variables and copy</h3>
              <div className="mt-4 grid gap-3 md:grid-cols-2">
                {vars.map((variable) => <label key={variable}><span className="label">{variable}</span><input className="input mt-1 w-full" value={values[variable] ?? ''} onChange={(e) => setValues({ ...values, [variable]: e.target.value })} /></label>)}
              </div>
              <button className="primary-button mt-4" onClick={() => void onRender(selected.id, values)}><Copy size={15} /> Render and copy</button>
            </div>
          )}
        </div>
      </main>
    </div>
  );
}
