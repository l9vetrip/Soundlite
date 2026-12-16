<script lang="ts">
  import { store } from "../stores/app.svelte";
  import VirtualTrackList from "../components/VirtualTrackList.svelte";

  let category = $state<"tracks" | "artists" | "albums" | "playlists">("tracks");

  function runSearch(q: string) {
    store.executeSearch(q);
  }
</script>

<section class="page">
  <div class="page-head">
    <h1>Поиск</h1>
    {#if store.searchQuery}
      <span class="query-pill">Запрос: «{store.searchQuery}»</span>
    {/if}
    {#if store.searchLoading}
      <span class="loading-pill">Поиск...</span>
    {/if}
  </div>

  <div class="tabs">
    <button class="tab" class:active={category === "tracks"} onclick={() => (category = "tracks")}>
      Треки
    </button>
    <button class="tab" class:active={category === "artists"} onclick={() => (category = "artists")}>
      Исполнители
    </button>
    <button class="tab" class:active={category === "albums"} onclick={() => (category = "albums")}>
      Альбомы
    </button>
    <button
      class="tab"
      class:active={category === "playlists"}
      onclick={() => (category = "playlists")}
    >
      Плейлисты
    </button>
  </div>

  {#if store.searchError}
    <div class="error-box">{store.searchError}</div>
  {/if}

  {#if store.searchHistory.length > 0 && !store.searchQuery}
    <div class="history-box">
      <div class="history-title">История запросов</div>
      <div class="history-chips">
        {#each store.searchHistory as term (term)}
          <button class="chip" onclick={() => runSearch(term)}>{term}</button>
        {/each}
      </div>
    </div>
  {/if}

  <VirtualTrackList
    tracks={store.searchResults}
    sourceLabel={`Поиск · ${store.searchQuery || "Все"}`}
    emptyText={store.searchQuery
      ? "Ничего не найдено."
      : "Введите запрос в верхней строке (Ctrl+K) и нажмите Enter."}
  />
</section>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 14px;
    height: 100%;
  }

  .page-head {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  h1 {
    margin: 0;
    font-size: 24px;
  }

  .query-pill,
  .loading-pill {
    font-size: 12px;
    padding: 4px 10px;
    border-radius: var(--radius-pill);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    color: var(--text-secondary);
  }

  .loading-pill {
    color: var(--accent);
    border-color: var(--border-accent);
  }

  .error-box {
    padding: 10px 12px;
    border-radius: var(--radius-sm);
    background: rgba(239, 68, 68, 0.12);
    border: 1px solid rgba(239, 68, 68, 0.4);
    color: var(--danger);
    font-size: 13px;
  }

  .tabs {
    display: flex;
    gap: 8px;
  }

  .tab {
    padding: 6px 14px;
    border-radius: var(--radius-pill);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    color: var(--text-secondary);
    font-size: 13px;
  }

  .tab.active {
    background: var(--accent-soft);
    border-color: var(--border-accent);
    color: var(--text-primary);
  }

  .history-box {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .history-title {
    font-size: 12px;
    color: var(--text-muted);
  }

  .history-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .chip {
    padding: 5px 11px;
    border-radius: var(--radius-pill);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    font-size: 12px;
    color: var(--text-secondary);
  }

  .chip:hover {
    border-color: var(--border-accent);
    color: var(--text-primary);
  }
</style>
