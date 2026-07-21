export type ClipboardKind = 'text' | 'code' | 'link' | 'image' | 'file' | 'json' | 'html' | 'rtf' | 'unknown';
export type SensitivePolicy = 'never' | 'expire' | 'encrypted';

export interface ClipboardItem {
  id: number;
  contentType: ClipboardKind;
  contentText: string | null;
  binaryPath: string | null;
  sourceApp: string | null;
  sourceTitle: string | null;
  isPinned: boolean;
  isSensitive: boolean;
  isEncrypted: boolean;
  copyCount: number;
  createdAt: string;
  lastCopiedAt: string;
  expiresAt: string | null;
  tags: string[];
  preview: string;
}

export interface ClipQuery {
  search?: string;
  kind?: ClipboardKind | null;
  pinnedOnly?: boolean;
  sensitiveOnly?: boolean;
  tag?: string | null;
  limit?: number;
  offset?: number;
}

export interface AppSettings {
  monitoringEnabled: boolean;
  pollIntervalMs: number;
  maxItems: number;
  retentionDays: number;
  captureImages: boolean;
  captureFiles: boolean;
  captureRichText: boolean;
  deduplicate: boolean;
  sensitivePolicy: SensitivePolicy;
  sensitiveTtlSeconds: number;
  excludedApps: string[];
  customSensitivePatterns: string[];
  globalShortcut: string;
  autostart: boolean;
  theme: 'system' | 'light' | 'dark';
  clearClipboardSeconds: number;
}

export interface Template {
  id: number;
  name: string;
  body: string;
  createdAt: string;
  updatedAt: string;
}

export interface AppStats {
  totalItems: number;
  pinnedItems: number;
  sensitiveItems: number;
  imageItems: number;
  storageBytes: number;
  monitoring: boolean;
  vaultUnlocked: boolean;
  backend: string;
}

export interface VaultStatus {
  configured: boolean;
  unlocked: boolean;
}

export interface RuntimeCapabilities {
  isSnap: boolean;
  globalShortcut: boolean;
  autostart: boolean;
  notifications: boolean;
  clipboardBackend: string;
}

export type TransformOperation =
  | 'uppercase'
  | 'lowercase'
  | 'titlecase'
  | 'trim'
  | 'remove-duplicate-lines'
  | 'sort-lines'
  | 'json-pretty'
  | 'json-minify'
  | 'base64-encode'
  | 'base64-decode'
  | 'url-encode'
  | 'url-decode'
  | 'escape-json'
  | 'unescape-json';
