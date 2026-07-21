import { Pause, Play, Search, ShieldAlert, Trash2 } from 'lucide-react';
import { useCallback, useEffect, useMemo, useState } from 'react';
import { enable as enableAutostart, disable as disableAutostart } from '@tauri-apps/plugin-autostart';
import { isPermissionGranted, requestPermission, sendNotification } from '@tauri-apps/plugin-notification';
import { register, unregisterAll } from '@tauri-apps/plugin-global-shortcut';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { api } from './lib/tauri';
import type {
  AppSettings,
  AppStats,
  ClipboardItem,
  ClipQuery,
  RuntimeCapabilities,
  Template,
  TransformOperation,
  VaultStatus,
} from './types';
import { Sidebar, type ViewFilter } from './components/Sidebar';
import { ClipCard } from './components/ClipCard';
import { DetailPanel } from './components/DetailPanel';
import { SettingsModal } from './components/SettingsModal';
import { TemplatesView } from './components/TemplatesView';

const defaultRuntime: RuntimeCapabilities = {
  isSnap: false,
  globalShortcut: false,
  autostart: false,
  notifications: false,
  clipboardBackend: 'Detecting…',
};

const defaults: AppSettings = {
  monitoringEnabled: true,
  pollIntervalMs: 650,
  maxItems: 5000,
  retentionDays: 90,
  captureImages: true,
  captureFiles: true,
  captureRichText: true,
  deduplicate: true,
  sensitivePolicy: 'never',
  sensitiveTtlSeconds: 60,
  excludedApps: ['KeePassXC', 'Bitwarden', '1Password'],
  customSensitivePatterns: [],
  globalShortcut: 'Ctrl+Shift+V',
  autostart: false,
  theme: 'system',
  clearClipboardSeconds: 0,
};

export default function App() {
  const [items, setItems] = useState<ClipboardItem[]>([]);
  const [activeFilter, setActiveFilter] = useState<ViewFilter>({ id: 'all' });
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const [search, setSearch] = useState('');
  const [settings, setSettings] = useState<AppSettings>(defaults);
  const [runtime, setRuntime] = useState<RuntimeCapabilities>(defaultRuntime);
  const [stats, setStats] = useState<AppStats | null>(null);
  const [vault, setVault] = useState<VaultStatus>({ configured: false, unlocked: false });
  const [templates, setTemplates] = useState<Template[]>([]);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const selected = useMemo(() => items.find((item) => item.id === selectedId) ?? null, [items, selectedId]);

  const refresh = useCallback(async () => {
    const query: ClipQuery = {
      search: search.trim() || undefined,
      kind: 'kind' in activeFilter ? activeFilter.kind : undefined,
      pinnedOnly: 'pinnedOnly' in activeFilter ? activeFilter.pinnedOnly : undefined,
      sensitiveOnly: 'sensitiveOnly' in activeFilter ? activeFilter.sensitiveOnly : undefined,
      limit: 300,
      offset: 0,
    };
    try {
      const [nextItems, nextStats] = await Promise.all([api.listItems(query), api.getStats()]);
      setItems(nextItems);
      setStats(nextStats);
      setError(null);
    } catch (cause) {
      setError(String(cause));
    } finally {
      setLoading(false);
    }
  }, [activeFilter, search]);

  const refreshTemplates = useCallback(async () => setTemplates(await api.listTemplates()), []);

  useEffect(() => {
    void Promise.all([
      api.getSettings().then(setSettings),
      api.runtimeCapabilities().then(setRuntime),
      api.vaultStatus().then(setVault),
      refreshTemplates(),
      refresh(),
    ]);
  }, [refresh, refreshTemplates]);

  useEffect(() => {
    const timer = window.setInterval(() => void refresh(), 1500);
    let unlisten: UnlistenFn | undefined;
    void listen<number>('clipnest://changed', () => void refresh()).then((dispose) => { unlisten = dispose; });
    return () => {
      window.clearInterval(timer);
      unlisten?.();
    };
  }, [refresh]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (settingsOpen || activeFilter.id === 'templates') return;
      if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
        if (items.length === 0) return;
        event.preventDefault();
        const currentIndex = selectedId == null ? -1 : items.findIndex((item) => item.id === selectedId);
        const delta = event.key === 'ArrowDown' ? 1 : -1;
        const nextIndex = currentIndex < 0
          ? (delta > 0 ? 0 : items.length - 1)
          : (currentIndex + delta + items.length) % items.length;
        setSelectedId(items[nextIndex].id);
        return;
      }
      if (event.key === 'Enter' && selectedId != null) {
        event.preventDefault();
        void mutate(async () => {
          await api.copyItem(selectedId);
          await getCurrentWindow().hide();
        }, 'Copied to clipboard');
        return;
      }
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'p' && selectedId != null) {
        event.preventDefault();
        void mutate(() => api.togglePin(selectedId));
        return;
      }
      if (event.key === 'Escape') {
        event.preventDefault();
        if (selectedId != null) setSelectedId(null);
        else void getCurrentWindow().hide();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [activeFilter.id, items, selectedId, settingsOpen]);

  useEffect(() => {
    const root = document.documentElement;
    const dark = settings.theme === 'dark' || (settings.theme === 'system' && window.matchMedia('(prefers-color-scheme: dark)').matches);
    root.classList.toggle('dark', dark);
  }, [settings.theme]);

  useEffect(() => {
    if (!runtime.globalShortcut) return;

    const configureShortcut = async () => {
      try {
        await unregisterAll();
        await register(settings.globalShortcut, async () => {
          const window = getCurrentWindow();
          await window.show();
          await window.unminimize();
          await window.setFocus();
        });
      } catch (cause) {
        console.warn('Global shortcut unavailable:', cause);
      }
    };
    void configureShortcut();
    return () => { void unregisterAll(); };
  }, [runtime.globalShortcut, settings.globalShortcut]);

  const notify = async (title: string, body: string) => {
    if (!runtime.notifications) return;
    try {
      let granted = await isPermissionGranted();
      if (!granted) granted = (await requestPermission()) === 'granted';
      if (granted) sendNotification({ title, body });
    } catch { /* desktop notification is optional */ }
  };

  const mutate = async (action: () => Promise<unknown>, message?: string) => {
    try {
      await action();
      await refresh();
      if (message) void notify('ClipNest', message);
    } catch (cause) { setError(String(cause)); }
  };

  const saveSettings = async (next: AppSettings) => {
    const normalized = runtime.autostart ? next : { ...next, autostart: false };
    await api.updateSettings(normalized);
    if (runtime.autostart && normalized.autostart !== settings.autostart) {
      try { normalized.autostart ? await enableAutostart() : await disableAutostart(); } catch (cause) { console.warn(cause); }
    }
    setSettings(normalized);
    await refresh();
  };

  if (activeFilter.id === 'templates') {
    return (
      <div className="flex h-screen bg-slate-50 text-slate-950 dark:bg-slate-950 dark:text-slate-50">
        <Sidebar active="templates" onChange={setActiveFilter} onSettings={() => setSettingsOpen(true)} monitoring={settings.monitoringEnabled} />
        <div className="min-w-0 flex-1"><TemplatesView templates={templates} onSave={async (id, name, body) => { await api.saveTemplate(id, name, body); await refreshTemplates(); }} onDelete={async (id) => { await api.deleteTemplate(id); await refreshTemplates(); }} onRender={async (id, values) => { await api.renderTemplate(id, values); void notify('ClipNest', 'Template copied'); }} /></div>
        <SettingsModal open={settingsOpen} settings={settings} stats={stats} vault={vault} runtime={runtime} onClose={() => setSettingsOpen(false)} onSave={saveSettings} onClear={async () => { await api.clearHistory(true); await refresh(); }} onUnlock={async (pass) => { await api.unlockVault(pass); setVault(await api.vaultStatus()); await refresh(); }} onConfigureVault={async (pass) => { await api.configureVault(pass); setVault(await api.vaultStatus()); }} onLock={async () => { await api.lockVault(); setVault(await api.vaultStatus()); await refresh(); }} />
      </div>
    );
  }

  return (
    <div className="flex h-screen overflow-hidden bg-slate-50 text-slate-950 dark:bg-slate-950 dark:text-slate-50">
      <Sidebar active={activeFilter.id} onChange={(filter) => { setActiveFilter(filter); setSelectedId(null); }} onSettings={() => setSettingsOpen(true)} monitoring={settings.monitoringEnabled} />
      <main className="flex min-w-0 flex-1 flex-col">
        <header className="flex items-center gap-3 border-b border-slate-200 bg-white/75 px-5 py-3 backdrop-blur dark:border-slate-800 dark:bg-slate-950/70">
          <div className="relative flex-1">
            <Search className="absolute left-3 top-1/2 -translate-y-1/2 text-slate-400" size={17} />
            <input autoFocus className="input w-full pl-10" value={search} onChange={(event) => setSearch(event.target.value)} placeholder="Search clips, tags, or source app…" />
          </div>
          <button className="secondary-button" onClick={() => void mutate(async () => { const enabled = !settings.monitoringEnabled; await api.setMonitoring(enabled); setSettings({ ...settings, monitoringEnabled: enabled }); }, settings.monitoringEnabled ? 'Monitoring paused' : 'Monitoring resumed')}>
            {settings.monitoringEnabled ? <Pause size={15} /> : <Play size={15} />}{settings.monitoringEnabled ? 'Pause' : 'Resume'}
          </button>
          <span className="hidden text-[11px] text-slate-400 2xl:inline">↑↓ select · Enter copy/hide · Ctrl+P pin · Esc close</span>
          <button className="secondary-button" onClick={() => void mutate(() => api.clearHistory(true))}><Trash2 size={15} /> Clear</button>
        </header>

        {error && <div className="m-4 flex items-start gap-3 rounded-xl border border-rose-200 bg-rose-50 p-3 text-sm text-rose-800 dark:border-rose-900 dark:bg-rose-950 dark:text-rose-200"><ShieldAlert size={18} className="mt-0.5 shrink-0" /><div className="min-w-0"><b>ClipNest error</b><p className="break-words text-xs">{error}</p></div></div>}

        <div className="min-h-0 flex-1 overflow-y-auto p-5">
          {loading ? <div className="grid h-full place-items-center text-sm text-slate-400">Loading clipboard history…</div> : items.length === 0 ? <div className="grid h-full place-items-center text-center"><div><div className="mx-auto grid h-14 w-14 place-items-center rounded-2xl bg-white shadow dark:bg-slate-900"><Search /></div><h2 className="mt-4 font-bold">No clips found</h2><p className="mt-1 text-sm text-slate-500">Copy something, change the filter, or resume monitoring.</p></div></div> : <div className="grid gap-3 md:grid-cols-2 2xl:grid-cols-3">{items.map((item) => <ClipCard key={item.id} item={item} selected={selectedId === item.id} onSelect={() => setSelectedId(item.id)} onCopy={() => void mutate(() => api.copyItem(item.id), 'Copied to clipboard')} onPin={() => void mutate(() => api.togglePin(item.id))} onDelete={() => void mutate(() => api.deleteItem(item.id))} />)}</div>}
        </div>
      </main>

      <DetailPanel item={selected} onClose={() => setSelectedId(null)} onCopy={() => selected && void mutate(() => api.copyItem(selected.id), 'Copied to clipboard')} onPin={() => selected && void mutate(() => api.togglePin(selected.id))} onDelete={() => selected && void mutate(async () => { await api.deleteItem(selected.id); setSelectedId(null); })} onTag={(tag) => selected && void mutate(() => api.addTag(selected.id, tag))} onRemoveTag={(tag) => selected && void mutate(() => api.removeTag(selected.id, tag))} onTransform={async (operation: TransformOperation) => { if (selected) await mutate(() => api.transform(selected.id, operation, true), 'Transformed result copied'); }} />

      <SettingsModal open={settingsOpen} settings={settings} stats={stats} vault={vault} runtime={runtime} onClose={() => setSettingsOpen(false)} onSave={saveSettings} onClear={async () => { await api.clearHistory(true); await refresh(); }} onUnlock={async (pass) => { await api.unlockVault(pass); setVault(await api.vaultStatus()); await refresh(); }} onConfigureVault={async (pass) => { await api.configureVault(pass); setVault(await api.vaultStatus()); }} onLock={async () => { await api.lockVault(); setVault(await api.vaultStatus()); await refresh(); }} />
    </div>
  );
}
