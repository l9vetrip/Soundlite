<script lang="ts">
  import { store } from "../stores/app.svelte";
</script>

<aside class="queue-drawer" aria-label="Очередь воспроизведения">
  <div class="queue-header">
    <strong>Очередь ({store.queue.length})</strong>
    <div class="queue-tools">
      {#if store.queue.length > 0}
        <button
          class="clear-btn"
          onclick={() => {
            store.queue = [];
            store.queueIndex = -1;
          }}
        >
          Очистить
        </button>
      {/if}
      <button class="close-icon" onclick={() => (store.queueOpen = false)}>✕</button>
    </div>
  </div>

  {#if store.queue.length === 0}
    <p class="queue-empty">Очередь пуста. Добавьте трек из поиска или библиотеки.</p>
  {:else}
    <div class="queue-list">
      {#each store.queue as item, idx (item.track.id + "-" + item.addedAt + "-" + idx)}
        <div class="q-item" class:active={idx === store.queueIndex}>
          <button
            class="q-main"
            onclick={() => {
              store.queueIndex = idx;
              store.currentTrack = item.track;
              store.durationMs = item.track.durationMs;
              store.positionMs = 0;
              store.isPlaying = true;
            }}
          >
            <span class="q-title">{item.track.title}</span>
            <span class="q-sub">{item.track.artist} · {item.sourceLabel}</span>
          </button>

          <div class="q-actions">
            <button
              title="Вверх"
              disabled={idx === 0}
              onclick={() => store.moveQueueItem(idx, idx - 1)}
            >
              ↑
            </button>
            <button
              title="Вниз"
              disabled={idx === store.queue.length - 1}
              onclick={() => store.moveQueueItem(idx, idx + 1)}
            >
              ↓
            </button>
            <button title="Удалить" onclick={() => store.removeQueueItem(idx)}>✕</button>
          </div>
        </div>
      {/each}
    </div>
  {/if}
</aside>

<style>
  .queue-drawer {
    width: 290px;
    flex-shrink: 0;
    background: var(--bg-sidebar);
    border-left: 1px solid var(--border-subtle);
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .queue-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .queue-tools {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .clear-btn {
    font-size: 12px;
    color: var(--text-secondary);
  }

  .clear-btn:hover {
    color: var(--accent);
  }

  .close-icon {
    width: 24px;
    height: 24px;
    border-radius: 4px;
    color: var(--text-secondary);
  }

  .close-icon:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .queue-empty {
    color: var(--text-muted);
    font-size: 13px;
  }

  .queue-list {
    flex: 1;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .q-item {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    padding: 6px 8px;
    border-radius: var(--radius-sm);
    background: var(--bg-surface);
    border: 1px solid transparent;
  }

  .q-item.active {
    border-color: var(--border-accent);
    background: var(--accent-soft);
  }

  .q-main {
    min-width: 0;
    flex: 1;
    text-align: left;
    display: flex;
    flex-direction: column;
  }

  .q-title {
    font-size: 12.5px;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .q-sub {
    font-size: 11px;
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .q-actions {
    display: flex;
    align-items: center;
    gap: 2px;
    font-size: 11px;
    color: var(--text-muted);
  }

  .q-actions button {
    padding: 2px 4px;
    border-radius: 4px;
  }

  .q-actions button:hover:not(:disabled) {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }
</style>
