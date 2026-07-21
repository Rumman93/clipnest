import { Lock, Save, ShieldCheck, X } from 'lucide-react';
import { useEffect, useState } from 'react';
import type { AppSettings, AppStats, RuntimeCapabilities, VaultStatus } from '../types';
import { bytes } from '../lib/format';
import { api } from '../lib/tauri';

interface SettingsModalProps {
  open: boolean;
  settings: AppSettings;
  stats: AppStats | null;
  vault: VaultStatus;
  runtime: RuntimeCapabilities;
  onClose: () => void;
  onSave: (settings: AppSettings) => Promise<void>;
  onClear: () => Promise<void>;
  onUnlock: (passphrase: string) => Promise<void>;
  onConfigureVault: (passphrase: string) => Promise<void>;
  onLock: () => Promise<void>;
}

export function SettingsModal({ open, settings, stats, vault, runtime, onClose, onSave, onClear, onUnlock, onConfigureVault, onLock }: SettingsModalProps) {
  const [draft, setDraft] = useState(settings);
  const [passphrase, setPassphrase] = useState('');
  const [saving, setSaving] = useState(false);
  const [backupPath, setBackupPath] = useState('');
  const [backupPassphrase, setBackupPassphrase] = useState('');
  const [backupBusy, setBackupBusy] = useState(false);
  const [backupMessage, setBackupMessage] = useState('');
  useEffect(() => setDraft(settings), [settings]);
  if (!open) return null;

  const submit = async () => {
    setSaving(true);
    try { await onSave(draft); onClose(); } finally { setSaving(false); }
  };

  return (
    <div className="fixed inset-0 z-50 grid place-items-center bg-slate-950/55 p-4 backdrop-blur-sm">
      <div className="max-h-[90vh] w-full max-w-3xl overflow-y-auto rounded-3xl border border-white/10 bg-white shadow-2xl dark:bg-slate-950">
        <header className="sticky top-0 z-10 flex items-center justify-between border-b border-slate-200 bg-white/95 px-6 py-4 backdrop-blur dark:border-slate-800 dark:bg-slate-950/95">
          <div><h2 className="text-xl font-black">Settings</h2><p className="text-sm text-slate-500">Privacy, capture, storage, and startup behavior.</p></div>
          <button className="icon-button" onClick={onClose}><X size={18} /></button>
        </header>

        <div className="space-y-8 p-6">
          <section>
            <h3 className="section-title">Capture</h3>
            <div className="settings-grid">
              <label className="setting-row"><span><b>Monitor clipboard</b><small>Capture new clipboard entries in the background.</small></span><input type="checkbox" checked={draft.monitoringEnabled} onChange={(e) => setDraft({ ...draft, monitoringEnabled: e.target.checked })} /></label>
              <label className="setting-row"><span><b>Capture images</b><small>Store PNG copies under the app data directory.</small></span><input type="checkbox" checked={draft.captureImages} onChange={(e) => setDraft({ ...draft, captureImages: e.target.checked })} /></label>
              <label className="setting-row"><span><b>Capture file paths</b><small>Recognize copied file URI lists and local paths.</small></span><input type="checkbox" checked={draft.captureFiles} onChange={(e) => setDraft({ ...draft, captureFiles: e.target.checked })} /></label>
              <label className="setting-row"><span><b>Capture rich text</b><small>Capture HTML and RTF when the desktop clipboard exposes those formats.</small></span><input type="checkbox" checked={draft.captureRichText} onChange={(e) => setDraft({ ...draft, captureRichText: e.target.checked })} /></label>
              <label className="setting-row"><span><b>Deduplicate</b><small>Move existing entries to the top instead of duplicating them.</small></span><input type="checkbox" checked={draft.deduplicate} onChange={(e) => setDraft({ ...draft, deduplicate: e.target.checked })} /></label>
              <label><span className="label">Polling interval (ms)</span><input className="input mt-1 w-full" type="number" min="250" max="5000" value={draft.pollIntervalMs} onChange={(e) => setDraft({ ...draft, pollIntervalMs: Number(e.target.value) })} /></label>
              <label><span className="label">Global shortcut</span><input className="input mt-1 w-full" value={draft.globalShortcut} disabled={!runtime.globalShortcut} onChange={(e) => setDraft({ ...draft, globalShortcut: e.target.value })} />{!runtime.globalShortcut && <small className="mt-1 block text-slate-500">Disabled in the strict Snap build</small>}</label>
            </div>
          </section>

          <section>
            <h3 className="section-title">Storage and retention</h3>
            <div className="grid gap-4 md:grid-cols-3">
              <label><span className="label">Maximum items</span><input className="input mt-1 w-full" type="number" min="100" max="100000" value={draft.maxItems} onChange={(e) => setDraft({ ...draft, maxItems: Number(e.target.value) })} /></label>
              <label><span className="label">Retention days</span><input className="input mt-1 w-full" type="number" min="1" max="3650" value={draft.retentionDays} onChange={(e) => setDraft({ ...draft, retentionDays: Number(e.target.value) })} /></label>
              <label><span className="label">Clear system clipboard after seconds</span><input className="input mt-1 w-full" type="number" min="0" max="3600" value={draft.clearClipboardSeconds} onChange={(e) => setDraft({ ...draft, clearClipboardSeconds: Number(e.target.value) })} /></label>
            </div>
            {stats && <p className="mt-3 text-xs text-slate-500">{stats.totalItems} items · {bytes(stats.storageBytes)} local storage · backend: {stats.backend}</p>}
          </section>

          <section>
            <h3 className="section-title">Sensitive data</h3>
            <div className="rounded-2xl border border-amber-200 bg-amber-50 p-4 text-sm text-amber-900 dark:border-amber-900 dark:bg-amber-950 dark:text-amber-200">
              <div className="flex gap-3"><ShieldCheck className="shrink-0" size={20} /><p>Secret detection is best-effort. Password managers and banking apps should also be added to the exclusion list.</p></div>
            </div>
            <div className="mt-4 grid gap-4 md:grid-cols-2">
              <label><span className="label">Sensitive-item policy</span><select className="input mt-1 w-full" value={draft.sensitivePolicy} onChange={(e) => setDraft({ ...draft, sensitivePolicy: e.target.value as AppSettings['sensitivePolicy'] })}><option value="never">Never save</option><option value="expire">Delete after TTL</option><option value="encrypted">Encrypt with vault</option></select></label>
              <label><span className="label">Sensitive TTL (seconds)</span><input className="input mt-1 w-full" type="number" min="10" max="86400" value={draft.sensitiveTtlSeconds} onChange={(e) => setDraft({ ...draft, sensitiveTtlSeconds: Number(e.target.value) })} /></label>
              <label className="md:col-span-2"><span className="label">Excluded apps, one per line</span><textarea className="input mt-1 min-h-24 w-full" value={draft.excludedApps.join('\n')} onChange={(e) => setDraft({ ...draft, excludedApps: e.target.value.split('\n').map(v => v.trim()).filter(Boolean) })} /></label>
              <label className="md:col-span-2"><span className="label">Custom sensitive regex patterns, one per line</span><textarea className="input mt-1 min-h-24 w-full font-mono text-xs" value={draft.customSensitivePatterns.join('\n')} onChange={(e) => setDraft({ ...draft, customSensitivePatterns: e.target.value.split('\n').map(v => v.trim()).filter(Boolean) })} /></label>
            </div>

            <div className="mt-4 rounded-2xl border border-slate-200 p-4 dark:border-slate-800">
              <div className="flex items-center justify-between"><div><b className="text-sm">Encrypted vault</b><p className="text-xs text-slate-500">{vault.configured ? (vault.unlocked ? 'Configured and unlocked' : 'Configured and locked') : 'Not configured'}</p></div><Lock size={18} /></div>
              <div className="mt-3 flex gap-2">
                <input className="input flex-1" type="password" value={passphrase} onChange={(e) => setPassphrase(e.target.value)} placeholder="Vault passphrase" />
                {!vault.configured && <button className="secondary-button" onClick={() => void onConfigureVault(passphrase)}>Configure</button>}
                {vault.configured && !vault.unlocked && <button className="secondary-button" onClick={() => void onUnlock(passphrase)}>Unlock</button>}
                {vault.unlocked && <button className="secondary-button" onClick={() => void onLock()}>Lock</button>}
              </div>
            </div>
          </section>

          <section>
            <h3 className="section-title">Backup and portable sync</h3>
            <p className="text-sm text-slate-500">Export to a Syncthing, Nextcloud, Dropbox, or removable-drive folder. Encrypted backups include clips, images, templates, and settings.</p>
            <div className="mt-4 grid gap-3">
              <label><span className="label">Absolute backup file path</span><input className="input mt-1 w-full font-mono text-xs" value={backupPath} onChange={(e) => setBackupPath(e.target.value)} placeholder="/home/user/Sync/clipnest-backup.enc.json" /></label>
              <label><span className="label">Backup passphrase</span><input className="input mt-1 w-full" type="password" value={backupPassphrase} onChange={(e) => setBackupPassphrase(e.target.value)} placeholder="At least 8 characters for encrypted backup" /></label>
              <div className="flex flex-wrap gap-2">
                <button className="secondary-button" disabled={backupBusy || !backupPath} onClick={() => void (async () => { setBackupBusy(true); setBackupMessage(''); try { await api.exportBackup(backupPath); setBackupMessage('Plain backup exported.'); } catch (e) { setBackupMessage(String(e)); } finally { setBackupBusy(false); } })()}>Export plain</button>
                <button className="secondary-button" disabled={backupBusy || !backupPath || backupPassphrase.length < 8} onClick={() => void (async () => { setBackupBusy(true); setBackupMessage(''); try { await api.exportEncryptedBackup(backupPath, backupPassphrase); setBackupMessage('Encrypted backup exported.'); } catch (e) { setBackupMessage(String(e)); } finally { setBackupBusy(false); } })()}>Export encrypted</button>
                <button className="secondary-button" disabled={backupBusy || !backupPath} onClick={() => void (async () => { setBackupBusy(true); setBackupMessage(''); try { const count = await api.importBackup(backupPath); setBackupMessage(`Imported ${count} clips.`); } catch (e) { setBackupMessage(String(e)); } finally { setBackupBusy(false); } })()}>Import plain</button>
                <button className="secondary-button" disabled={backupBusy || !backupPath || backupPassphrase.length < 8} onClick={() => void (async () => { setBackupBusy(true); setBackupMessage(''); try { const count = await api.importEncryptedBackup(backupPath, backupPassphrase); setBackupMessage(`Imported ${count} clips from encrypted backup.`); } catch (e) { setBackupMessage(String(e)); } finally { setBackupBusy(false); } })()}>Import encrypted</button>
              </div>
              {backupMessage && <p className="break-words text-xs text-slate-500">{backupMessage}</p>}
            </div>
          </section>

          <section>
            <h3 className="section-title">System</h3>
            <label className="setting-row"><span><b>Launch at login</b><small>{runtime.autostart ? 'Start ClipNest automatically for the current user.' : 'Disabled in the strict Snap build. Use the desktop startup settings if needed.'}</small></span><input type="checkbox" checked={runtime.autostart && draft.autostart} disabled={!runtime.autostart} onChange={(e) => setDraft({ ...draft, autostart: e.target.checked })} /></label>
            {runtime.isSnap && <p className="mt-3 text-xs text-slate-500">Snap runtime backend: {runtime.clipboardBackend}. Notifications, autostart, and global shortcuts are intentionally disabled to avoid unsupported portal calls.</p>}
            <label className="mt-3 block"><span className="label">Theme</span><select className="input mt-1 w-full max-w-xs" value={draft.theme} onChange={(e) => setDraft({ ...draft, theme: e.target.value as AppSettings['theme'] })}><option value="system">System</option><option value="light">Light</option><option value="dark">Dark</option></select></label>
          </section>

          <section className="rounded-2xl border border-rose-200 bg-rose-50 p-4 dark:border-rose-950 dark:bg-rose-950/40">
            <h3 className="font-bold text-rose-800 dark:text-rose-300">Danger zone</h3>
            <p className="mt-1 text-sm text-rose-700 dark:text-rose-400">Delete all unpinned clipboard history and associated image files.</p>
            <button className="mt-3 rounded-xl bg-rose-600 px-4 py-2 text-sm font-bold text-white" onClick={() => void onClear()}>Clear unpinned history</button>
          </section>
        </div>

        <footer className="sticky bottom-0 flex justify-end gap-2 border-t border-slate-200 bg-white/95 px-6 py-4 backdrop-blur dark:border-slate-800 dark:bg-slate-950/95">
          <button className="secondary-button" onClick={onClose}>Cancel</button>
          <button className="primary-button" disabled={saving} onClick={() => void submit()}><Save size={15} /> {saving ? 'Saving…' : 'Save settings'}</button>
        </footer>
      </div>
    </div>
  );
}
