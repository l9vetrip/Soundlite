<script lang="ts">
  import { onMount } from "svelte";
  import { store } from "../stores/app.svelte";
  import { bridge, type CacheStats, type DiagnosticsReport } from "../services/tauriBridge";

  let diagReport = $state<DiagnosticsReport | null>(null);
  let diagLoading = $state(false);
  let cacheStats = $state<CacheStats>({ files_count: 0, total_bytes: 0 });
  let saveNote = $state("");

  onMount(() => {
    bridge
      .dbGetCacheStats()
      .then((s) => (cacheStats = s))
      .catch(() => {});
  });

  async function saveAllSettings() {
    await store.persistSettings();
    try {
      await bridge.netSetConfig(store.network);
    } catch {
      // ignore outside Tauri
    }
    saveNote = "Настройки сохранены";
    setTimeout(() => (saveNote = ""), 2500);
  }

  async function clearCache() {
    await bridge.dbClearCache().catch(() => {});
    cacheStats = { files_count: 0, total_bytes: 0 };
  }

  async function runDiagnostics() {
    diagLoading = true;
    try {
      await bridge.netSetConfig(store.network);
      diagReport = await bridge.netRunDiagnostics();
    } catch (err) {
      diagReport = {
        checks: [],
        summary: `Ошибка диагностики: ${String(err)}`,
      };
    } finally {
      diagLoading = false;
    }
  }
</script>

<section class="page">
  <div class="page-head">
    <h1>Настройки</h1>
    <div class="head-actions">
      {#if saveNote}
        <span class="save-note">{saveNote}</span>
      {/if}
      <button class="accent-btn" onclick={saveAllSettings}>Сохранить настройки</button>
    </div>
  </div>

  <div class="settings-grid">
    <div class="card">
      <h2>Внешний вид и производительность</h2>
      <label class="row">
        <span>Масштаб интерфейса ({Math.round(store.settings.uiScale * 100)}%)</span>
        <input
          type="range"
          min="0.85"
          max="1.2"
          step="0.05"
          bind:value={store.settings.uiScale}
        />
      </label>
      <label class="row">
        <span>Сворачивать в системный трей при закрытии</span>
        <input type="checkbox" bind:checked={store.settings.minimizeToTray} />
      </label>
      <label class="row">
        <span>Уменьшить анимации (экономия CPU)</span>
        <input type="checkbox" bind:checked={store.settings.reduceMotion} />
      </label>
      <label class="row">
        <span>Запускать вместе с Windows</span>
        <input type="checkbox" bind:checked={store.settings.autostart} />
      </label>
    </div>

    <div class="card">
      <h2>Воспроизведение и кэш</h2>
      <label class="row">
        <span>Качество потока</span>
        <select bind:value={store.settings.streamQuality}>
          <option value="high">Высокое (доступное)</option>
          <option value="standard">Стандартное (экономия трафика)</option>
        </select>
      </label>
      <label class="row">
        <span>Эквалайзер (отключаемый модуль)</span>
        <input type="checkbox" bind:checked={store.settings.equalizerEnabled} />
      </label>
      <label class="row">
        <span>Лимит кэша обложек (МБ)</span>
        <input type="number" min="50" max="2048" step="50" bind:value={store.settings.cacheLimitMb} />
      </label>
      <div class="row">
        <span>
          Занято кэшем: {cacheStats.files_count} файлов ({(cacheStats.total_bytes / 1048576).toFixed(1)} МБ)
        </span>
        <button class="secondary-btn" onclick={clearCache}>Очистить кэш</button>
      </div>
    </div>

    <div class="card">
      <h2>Сеть и доступ в России</h2>
      <label class="row">
        <span>Режим прокси</span>
        <select bind:value={store.network.proxyMode}>
          <option value="system">Системный прокси Windows</option>
          <option value="custom">Свой HTTP / HTTPS / SOCKS5</option>
          <option value="direct">Напрямую (без прокси)</option>
        </select>
      </label>

      {#if store.network.proxyMode === "custom"}
        <label class="field">
          <span>Адрес прокси (http://127.0.0.1:10808 или socks5://127.0.0.1:1080)</span>
          <input
            type="text"
            bind:value={store.network.customProxyUrl}
            placeholder="socks5://127.0.0.1:1080"
          />
        </label>
      {/if}

      <label class="row">
        <span>DNS over HTTPS (DoH)</span>
        <input type="checkbox" bind:checked={store.network.dohEnabled} />
      </label>

      {#if store.network.dohEnabled}
        <label class="field">
          <span>DoH-сервер</span>
          <input type="text" bind:value={store.network.dohUrl} />
        </label>
      {/if}

      <label class="field">
        <span>Резервный маршрут API (опционально)</span>
        <input type="text" bind:value={store.network.fallbackApiBase} placeholder="https://..." />
      </label>

      <label class="field">
        <span>Резервный маршрут обложек/аудио (опционально)</span>
        <input type="text" bind:value={store.network.fallbackMediaBase} placeholder="https://..." />
      </label>

      <div class="diag-row">
        <button class="accent-btn" disabled={diagLoading} onclick={runDiagnostics}>
          {diagLoading ? "Проверка..." : "Проверить подключение"}
        </button>

        {#if diagReport}
          <div class="diag-summary">{diagReport.summary}</div>
          <div class="diag-list">
            {#each diagReport.checks as check (check.name)}
              <div class="diag-item" class:ok={check.ok} class:fail={!check.ok}>
                <div class="diag-top">
                  <strong>{check.ok ? "✓" : "✕"} {check.name}</strong>
                  <span>{check.latencyMs} мс {check.usedFallback ? "(резерв)" : ""}</span>
                </div>
                {#if check.errorReason}
                  <div class="diag-err">{check.errorReason}</div>
                {/if}
              </div>
            {/each}
          </div>
        {/if}
      </div>
    </div>

    <div class="card">
      <h2>Горячие клавиши и о приложении</h2>
      <ul class="hotkey-list">
        <li><kbd>Ctrl + K</kbd> — Быстрый поиск</li>
        <li><kbd>Space</kbd> — Пауза / Воспроизведение</li>
        <li><kbd>Media Play/Pause</kbd>, <kbd>Next</kbd>, <kbd>Prev</kbd> — Глобальное управление</li>
      </ul>
      <p class="about-line">SoundLite · Tauri 2 + Rust + Svelte 5 · Оптимизировано для Windows x64</p>
    </div>
  </div>
</section>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .page-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .head-actions {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .save-note {
    font-size: 12px;
    color: var(--success);
  }

  h1 {
    margin: 0;
    font-size: 24px;
  }

  .settings-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(330px, 1fr));
    gap: 14px;
  }

  .card {
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
    padding: 16px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .card h2 {
    margin: 0;
    font-size: 15px;
    color: var(--text-primary);
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    font-size: 13px;
    color: var(--text-secondary);
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12px;
    color: var(--text-secondary);
  }

  input[type="text"],
  input[type="number"],
  select {
    height: 32px;
    padding: 0 10px;
    border-radius: var(--radius-sm);
    background: var(--bg-root);
    border: 1px solid var(--border-subtle);
    color: var(--text-primary);
    outline: none;
  }

  input[type="checkbox"],
  input[type="range"] {
    accent-color: var(--accent);
  }

  .diag-row {
    display: flex;
    flex-direction: column;
    gap: 10px;
    align-items: stretch;
  }

  .accent-btn {
    align-self: flex-start;
    padding: 7px 14px;
    border-radius: var(--radius-pill);
    background: var(--accent);
    color: #fff;
    font-weight: 600;
    font-size: 12.5px;
  }

  .secondary-btn {
    padding: 5px 12px;
    border-radius: var(--radius-pill);
    background: var(--bg-surface-hover);
    color: var(--text-primary);
    font-size: 12px;
  }

  .diag-summary {
    font-size: 12.5px;
    color: var(--text-primary);
  }

  .diag-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .diag-item {
    padding: 8px 10px;
    border-radius: var(--radius-sm);
    background: var(--bg-root);
    border: 1px solid var(--border-subtle);
    font-size: 12px;
  }

  .diag-item.ok {
    border-color: rgba(34, 197, 94, 0.4);
  }

  .diag-item.fail {
    border-color: rgba(239, 68, 68, 0.45);
  }

  .diag-top {
    display: flex;
    justify-content: space-between;
  }

  .diag-err {
    margin-top: 4px;
    color: var(--danger);
    font-size: 11.5px;
  }

  .hotkey-list {
    margin: 0;
    padding-left: 18px;
    color: var(--text-secondary);
    font-size: 13px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  kbd {
    padding: 1px 6px;
    border-radius: 4px;
    background: var(--bg-root);
    border: 1px solid var(--border-subtle);
    font-size: 11px;
    color: var(--text-primary);
  }

  .about-line {
    margin: 4px 0 0;
    font-size: 12px;
    color: var(--text-muted);
  }
</style>
