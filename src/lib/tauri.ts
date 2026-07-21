import { invoke } from '@tauri-apps/api/core';
import type {
  AppSettings,
  AppStats,
  ClipboardItem,
  ClipQuery,
  RuntimeCapabilities,
  Template,
  TransformOperation,
  VaultStatus,
} from '../types';

export const api = {
  listItems: (query: ClipQuery) => invoke<ClipboardItem[]>('list_items', { query }),
  getItem: (id: number) => invoke<ClipboardItem>('get_item', { id }),
  copyItem: (id: number) => invoke<void>('copy_item', { id }),
  deleteItem: (id: number) => invoke<void>('delete_item', { id }),
  togglePin: (id: number) => invoke<boolean>('toggle_pin', { id }),
  clearHistory: (keepPinned = true) => invoke<number>('clear_history', { keepPinned }),
  addTag: (id: number, tag: string) => invoke<void>('add_tag', { id, tag }),
  removeTag: (id: number, tag: string) => invoke<void>('remove_tag', { id, tag }),
  listTags: () => invoke<string[]>('list_tags'),
  transform: (id: number, operation: TransformOperation, copyResult = true) =>
    invoke<string>('transform_item', { id, operation, copyResult }),
  getSettings: () => invoke<AppSettings>('get_settings'),
  updateSettings: (settings: AppSettings) => invoke<void>('update_settings', { settings }),
  setMonitoring: (enabled: boolean) => invoke<void>('set_monitoring', { enabled }),
  getStats: () => invoke<AppStats>('get_stats'),
  runtimeCapabilities: () => invoke<RuntimeCapabilities>('runtime_capabilities'),
  listTemplates: () => invoke<Template[]>('list_templates'),
  saveTemplate: (id: number | null, name: string, body: string) =>
    invoke<Template>('save_template', { id, name, body }),
  deleteTemplate: (id: number) => invoke<void>('delete_template', { id }),
  renderTemplate: (id: number, values: Record<string, string>) =>
    invoke<string>('render_template', { id, values }),
  exportBackup: (path: string) => invoke<void>('export_backup', { path }),
  importBackup: (path: string) => invoke<number>('import_backup', { path }),
  exportEncryptedBackup: (path: string, passphrase: string) => invoke<void>('export_encrypted_backup', { path, passphrase }),
  importEncryptedBackup: (path: string, passphrase: string) => invoke<number>('import_encrypted_backup', { path, passphrase }),
  vaultStatus: () => invoke<VaultStatus>('vault_status'),
  configureVault: (passphrase: string) => invoke<void>('configure_vault', { passphrase }),
  unlockVault: (passphrase: string) => invoke<void>('unlock_vault', { passphrase }),
  lockVault: () => invoke<void>('lock_vault'),
  showMainWindow: () => invoke<void>('show_main_window'),
};
