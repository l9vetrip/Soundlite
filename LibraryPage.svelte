<script lang="ts">
  import { store } from "../stores/app.svelte";
  import { bridge } from "../services/tauriBridge";
  import VirtualTrackList from "../components/VirtualTrackList.svelte";

  interface Props {
    initialTab?: "likes" | "playlists" | "following" | "recent" | "local";
  }

  let { initialTab = "likes" }: Props = $props();
  let activeTab = $state<"likes" | "playlists" | "following" | "recent" | "local">("likes");
  let filterText = $state("");
  let localDir = $state("");
  let scanStatus = $state("");

  $effect(() => {
    activeTab = initialTab;
  });

  let filteredLikes = $derived(
    filterText.trim()
      ? store.likedTracks.filter(
          (t) =>
            t.title.toLowerCase().includes(filterText.toLowerCase()) ||
            t.artist.toLowerCase().includes(filterText.toLowerCase())
        )
      : store.likedTracks
  );

  let filteredLocal = $derived(
    filterText.trim()
      ? store.localTracks.filter(
          (t) =>
            t.title.toLowerCase().includes(filterText.toLowerCase()) ||
            t.artist.toLowerCase().includes(filterText.toLowerCase())
        )
      : store.localTracks
  );

  async function scanLocalFolder() {
    if (!localDir.trim()) {
      scanStatus = "Укажите путь к папке с музыкой (например, C:\\Music).";
      return;
    }
    try {
      const found = await bridge.scanLocalAudioDir(localDir.trim());
      store.localTracks = found;
      scanStatus = `Найдено треков: ${found.length}`;
    } catch (err) {
      scanStatus = String(err);
    }
  }
</script>

<section class="page">
  <div class="page-head">
    <h1>Библиотека</h1>
    <input
      class="filter-input"
      type="text"
      bind:value={filterText}
      placeholder="Фильтр..."
      aria-label="Фильтр по библиотеке"
    />
  </div>

  <div class="tabs">
    <button class="tab" class:active={activeTab === "likes"} onclick={() => (activeTab = "likes")}>
      Любимые треки ({store.likedTracks.length})
    </button>
    <button
      class="tab"
      class:active={activeTab === "playlists"}
      onclick={() => (activeTab = "playlists")}
    >
      Мои плейлисты
    </button>
    <button
      class="tab"
      class:active={activeTab === "following"}
      onclick={() => (activeTab = "following")}
    >
      Подписки
    </button>
    <button class="tab" class:active={activeTab === "recent"} onclick={() => (activeTab = "recent")}>
      Недавние
    </button>
    <button class="tab" class:active={activeTab === "local"} onclick={() => (activeTab = "local")}>
      Локальные файлы ({store.localTracks.length})
    </button>
  </div>

  {#if activeTab === "likes"}
    <VirtualTrackList
      tracks={filteredLikes}
      sourceLabel="Библиотека · Любимые треки"
      emptyText="Понравившиеся треки появятся после входа в аккаунт SoundCloud."
    />
  {:else if activeTab === "recent"}
    <VirtualTrackList
      tracks={store.recentTracks}
      sourceLabel="Библиотека · Недавние"
      emptyText="История прослушиваний пуста."
    />
  {:else if activeTab === "local"}
    <div class="local-bar">
      <input
        class="dir-input"
        type="text"
        bind:value={localDir}
        placeholder="Путь к папке (например, D:\Music)"
      />
      <button class="scan-btn" onclick={scanLocalFolder}>Сканировать MP3/FLAC/WAV</button>
      {#if scanStatus}
        <span class="scan-status">{scanStatus}</span>
      {/if}
    </div>
    <VirtualTrackList
      tracks={filteredLocal}
      sourceLabel="Локальные аудиофайлы"
      emptyText="Укажите папку выше, чтобы воспроизводить локальные MP3, FLAC, WAV и OGG файлы."
    />
  {:else}
    <div class="empty-note">
      Раздел синхронизируется с вашим аккаунтом SoundCloud после авторизации.
    </div>
  {/if}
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
    justify-content: space-between;
    gap: 12px;
  }

  h1 {
    margin: 0;
    font-size: 24px;
  }

  .filter-input {
    width: 220px;
    height: 32px;
    padding: 0 12px;
    border-radius: var(--radius-pill);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    color: var(--text-primary);
    outline: none;
    font-size: 13px;
  }

  .filter-input:focus {
    border-color: var(--accent);
  }

  .tabs {
    display: flex;
    flex-wrap: wrap;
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

  .local-bar {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .dir-input {
    flex: 1;
    min-width: 220px;
    height: 34px;
    padding: 0 12px;
    border-radius: var(--radius-sm);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    color: var(--text-primary);
    outline: none;
  }

  .scan-btn {
    height: 34px;
    padding: 0 14px;
    border-radius: var(--radius-pill);
    background: var(--accent);
    color: #fff;
    font-weight: 600;
    font-size: 12.5px;
  }

  .scan-status {
    font-size: 12px;
    color: var(--text-secondary);
  }

  .empty-note {
    padding: 28px;
    text-align: center;
    color: var(--text-muted);
    border: 1px dashed var(--border-subtle);
    border-radius: var(--radius-md);
  }
</style>
