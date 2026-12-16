<script lang="ts">
  import { store } from "../stores/app.svelte";
  import VirtualTrackList from "../components/VirtualTrackList.svelte";

  let activeTab = $state<"feed" | "recent" | "charts">("feed");
</script>

<section class="page">
  <div class="page-head">
    <div>
      <h1>Главная</h1>
      <p class="muted">Лента подписок, свежие релизы и недавние треки</p>
    </div>

    {#if !store.auth.isAuthenticated}
      <button class="accent-btn" onclick={() => (store.authModalOpen = true)}>
        Войти в SoundCloud
      </button>
    {/if}
  </div>

  <div class="tabs">
    <button class="tab" class:active={activeTab === "feed"} onclick={() => (activeTab = "feed")}>
      Лента
    </button>
    <button class="tab" class:active={activeTab === "charts"} onclick={() => (activeTab = "charts")}>
      Рекомендации
    </button>
    <button class="tab" class:active={activeTab === "recent"} onclick={() => (activeTab = "recent")}>
      Недавно прослушанные
    </button>
  </div>

  {#if activeTab === "feed"}
    <VirtualTrackList
      tracks={store.feedTracks}
      sourceLabel="Главная · Лента"
      emptyText={store.auth.isAuthenticated
        ? "Лента пока пуста. Нажмите «Обновить» или выберите треки в поиске."
        : "Войдите в аккаунт SoundCloud, чтобы загрузить персональную ленту и подписки."}
    />
  {:else if activeTab === "charts"}
    <VirtualTrackList
      tracks={store.feedTracks}
      sourceLabel="Главная · Рекомендации"
      emptyText="Рекомендации появятся после подключения модуля SoundCloud API (Этап 5)."
    />
  {:else}
    <VirtualTrackList
      tracks={store.recentTracks}
      sourceLabel="Недавно прослушанные"
      emptyText="Вы ещё не включали треки в этой сессии."
    />
  {/if}
</section>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 16px;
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

  .muted {
    margin: 4px 0 0;
    color: var(--text-secondary);
    font-size: 13px;
  }

  .accent-btn {
    padding: 8px 16px;
    border-radius: var(--radius-pill);
    background: var(--accent);
    color: #fff;
    font-weight: 600;
    font-size: 13px;
  }

  .accent-btn:hover {
    background: var(--accent-hover);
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
</style>
