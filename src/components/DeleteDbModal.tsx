import { useEffect, useState } from 'react';
import { AlertTriangle, Loader2, RefreshCw, Trash2, X } from 'lucide-react';
import { useI18n } from '../i18n';
import { api } from '../lib/api';

interface DeleteDbModalProps {
  open: boolean;
  engine: 'mysql' | 'postgres';
  onClose: () => void;
  onDeleted: (name: string, engine: 'mysql' | 'postgres') => void;
}

export function DeleteDbModal({
  open,
  engine,
  onClose,
  onDeleted,
}: DeleteDbModalProps) {
  const { t, format } = useI18n();
  const [name, setName] = useState('');
  const [databases, setDatabases] = useState<string[]>([]);
  const [loadingList, setLoadingList] = useState(false);
  const [deleting, setDeleting] = useState(false);
  const [confirming, setConfirming] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const loadDatabases = async () => {
    setLoadingList(true);
    setError(null);
    try {
      const list = await api.listDatabases(engine);
      setDatabases(list);
    } catch (e) {
      setDatabases([]);
      setError(String(e));
    } finally {
      setLoadingList(false);
    }
  };

  useEffect(() => {
    if (!open) return;
    setName('');
    setConfirming(false);
    void loadDatabases();
  }, [open, engine]);

  if (!open) return null;

  const engineLabel = engine === 'postgres' ? 'PostgreSQL' : 'MariaDB / MySQL';
  const trimmedName = name.trim();

  const handleConfirmDelete = async () => {
    if (!trimmedName) return;
    setDeleting(true);
    setError(null);
    try {
      const updated = await api.deleteDatabase(engine, trimmedName);
      setDatabases(updated);
      onDeleted(trimmedName, engine);
      setName('');
      setConfirming(false);
    } catch (e) {
      setError(String(e));
      setConfirming(false);
    } finally {
      setDeleting(false);
    }
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/55 p-4"
      onClick={() => !deleting && onClose()}
    >
      <div
        className="w-full max-w-[460px] rounded-lg border overflow-hidden"
        style={{ background: 'var(--bg-surface)', borderColor: 'var(--border)' }}
        onClick={(e) => e.stopPropagation()}
      >
        <div
          className="flex items-center justify-between px-4 py-3 border-b"
          style={{ borderColor: 'var(--border)' }}
        >
          <div className="flex items-center gap-2">
            <Trash2 size={15} style={{ color: 'var(--red)' }} />
            <span className="font-semibold text-[14px]">{t.deleteDb.title}</span>
            <span
              className="font-mono text-[10px] px-1.5 py-0.5 rounded"
              style={{ background: 'var(--accent-soft)', color: 'var(--accent)' }}
            >
              {engineLabel}
            </span>
          </div>
          <button
            type="button"
            disabled={deleting}
            onClick={onClose}
            className="ui-btn p-1"
            aria-label={t.about.close}
          >
            <X size={14} />
          </button>
        </div>

        <div className="p-4 flex flex-col gap-3">
          <div className="flex flex-col gap-1 text-[12px]">
            <span style={{ color: 'var(--text-muted)' }}>{t.deleteDb.nameLabel}</span>
            <div className="flex items-center gap-2">
              <input
                type="text"
                value={name}
                onChange={(e) => {
                  setName(e.target.value);
                  setConfirming(false);
                }}
                onKeyDown={(e) => {
                  if (e.key === 'Enter' && !deleting && trimmedName) {
                    setConfirming(true);
                  }
                }}
                placeholder={t.deleteDb.namePlaceholder}
                className="ui-input font-mono flex-1"
                autoFocus
              />
              <button
                type="button"
                disabled={deleting || !trimmedName}
                onClick={() => setConfirming(true)}
                className="ui-btn ui-btn-danger text-[12px]"
              >
                <Trash2 size={13} />
                <span>{t.deleteDb.deleteBtn}</span>
              </button>
            </div>
          </div>

          {confirming && trimmedName && (
            <div
              className="p-2.5 rounded border flex flex-col gap-2 text-[11px]"
              style={{
                background: 'var(--red-soft)',
                borderColor: 'var(--red)',
                color: 'var(--red)',
              }}
            >
              <div className="flex items-start gap-2">
                <AlertTriangle size={14} className="shrink-0 mt-0.5" />
                <span>{format(t.deleteDb.confirmWarning, { name: trimmedName })}</span>
              </div>
              <div className="flex items-center justify-end gap-2">
                <button
                  type="button"
                  disabled={deleting}
                  onClick={() => setConfirming(false)}
                  className="ui-btn text-[11px] py-0.5 px-2.5"
                >
                  {t.packages.cancel}
                </button>
                <button
                  type="button"
                  disabled={deleting}
                  onClick={() => void handleConfirmDelete()}
                  className="ui-btn text-[11px] py-0.5 px-2.5 font-semibold"
                  style={{
                    background: 'var(--red)',
                    borderColor: 'var(--red)',
                    color: '#ffffff',
                  }}
                >
                  {deleting ? (
                    <Loader2 size={12} className="animate-spin" />
                  ) : (
                    <Trash2 size={12} />
                  )}
                  <span>{t.deleteDb.confirmBtn}</span>
                </button>
              </div>
            </div>
          )}

          {error && (
            <div
              className="font-mono text-[11px] px-2.5 py-2 rounded border selectable"
              style={{
                background: 'var(--red-soft)',
                borderColor: 'var(--red)',
                color: 'var(--red)',
              }}
            >
              {error}
            </div>
          )}

          <div className="flex flex-col gap-1.5">
            <div className="flex items-center justify-between">
              <span className="text-[11px] font-medium" style={{ color: 'var(--text-muted)' }}>
                {t.deleteDb.existingTitle} ({databases.length})
              </span>
              <button
                type="button"
                disabled={loadingList}
                onClick={() => void loadDatabases()}
                className="ui-btn text-[10px] py-0.5 px-2"
              >
                <RefreshCw size={11} className={loadingList ? 'animate-spin' : ''} />
                <span>{t.logs.refresh}</span>
              </button>
            </div>

            <div
              className="rounded border p-2 max-h-[180px] overflow-y-auto"
              style={{ background: 'var(--bg-input)', borderColor: 'var(--border)' }}
            >
              {loadingList ? (
                <div
                  className="flex items-center justify-center gap-2 py-4 text-[11px]"
                  style={{ color: 'var(--text-muted)' }}
                >
                  <Loader2 size={13} className="animate-spin" />
                  <span>{t.deleteDb.loading}</span>
                </div>
              ) : databases.length === 0 ? (
                <div
                  className="text-center py-4 text-[11px]"
                  style={{ color: 'var(--text-dim)' }}
                >
                  {t.deleteDb.empty}
                </div>
              ) : (
                <div className="flex flex-wrap gap-1.5">
                  {databases.map((db) => {
                    const selected = db === trimmedName;
                    return (
                      <button
                        key={db}
                        type="button"
                        onClick={() => {
                          setName(db);
                          setConfirming(false);
                        }}
                        className="font-mono text-[11px] px-2 py-0.5 rounded border cursor-pointer transition-colors"
                        style={{
                          background: selected ? 'var(--red-soft)' : 'var(--bg-surface)',
                          borderColor: selected ? 'var(--red)' : 'var(--border)',
                          color: selected ? 'var(--red)' : 'var(--text-primary)',
                        }}
                      >
                        {db}
                      </button>
                    );
                  })}
                </div>
              )}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
