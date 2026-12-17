<script lang="ts">
  import { store } from "../stores/app.svelte";
  import VirtualTrackList from "../components/VirtualTrackList.svelte";

  function playTrending(idx: number) {
    store.playQueueWithList(store.trendingTracks, idx, "Популярное");
  }

  function playPlaylist(tracks: typeof store.trendingTracks, title: string) {
    if (tracks.length === 0) return;
    store.playQueueWithList(tracks, 0, title);
  }
</script>

<section class="home-page">
  <div class="hero-row">
    <div>
      <h1>
        {#if store.auth.isAuthenticated && store.profile}
          С возвращением, {store.profile.username}
        {:else}
          Главная
        {/if}
      </h1>
      <p class="muted">Свежая лента SoundCloud, плейлисты и популярные треки</p>
    </div>

    <div class="hero-actions">
      {#if store.auth.isAuthenticated}
        <button class="secondary-btn" onclick={() => store.loadHomeFeed()} disabled={store.homeLoading}>
          {store.homeLoading ? "Обновление..." : "↻ Обновить ленту"}
        </button>
      {:else}
        <button class="accent-btn" onclick={() => (store.authModalOpen = true)}>
          Войти в SoundCloud
        </button>
      {/if}
    </div>
  </div>

  {#if !store.auth.isAuthenticated}
    <div class="guest-banner">
      <div>
        <h2>Подключите аккаунт SoundCloud</h2>
        <p>Загрузим вашу ленту, любимые треки, плейлисты и рекомендации.</p>
      </div>
      <button class="accent-btn" onclick={() => (store.authModalOpen = true)}>Войти</button>
    </div>
  {:else}
    {#if store.trendingTracks.length > 0}
      <div class="section">
        <div class="section-head">
          <h2>Популярное сейчас</h2>
        </div>
        <div class="cards-row">
          {#each store.trendingTracks.slice(0, 12) as track, idx (track.id)}
            <button class="sc-card" onclick={() => playTrending(idx)}>
              <div class="card-cover">
                {#if track.artworkUrl}
                  <img src={track.artworkUrl} alt={track.title} loading="lazy" decoding="async" />
                {:else}
                  <div class="cover-fallback">♪</div>
                {/if}
                <span class="play-badge">▶</span>
              </div>
              <div class="card-title">{track.title}</div>
              <div class="card-sub">{track.artist}</div>
            </button>
          {/each}
        </div>
      </div>
    {/if}

    {#if store.playlists.length > 0}
      <div class="section">
        <div class="section-head">
          <h2>Твои плейлисты</h2>
        </div>
        <div class="cards-row">
          {#each store.playlists as pl (pl.id)}
            <button class="sc-card" onclick={() => playPlaylist(pl.tracks, pl.title)}>
              <div class="card-cover">
                {#if pl.artworkUrl}
                  <img src={pl.artworkUrl} alt={pl.title} loading="lazy" decoding="async" />
                {:else}
                  <div class="cover-fallback">▤</div>
                {/if}
                <span class="play-badge">▶</span>
              </div>
              <div class="card-title">{pl.title}</div>
              <div class="card-sub">{pl.trackCount} треков</div>
            </button>
          {/each}
        </div>
      </div>
    {/if}

    <div class="section list-section">
      <div class="section-head">
        <h2>Твоя лента и любимое</h2>
      </div>
      <VirtualTrackList
        tracks={store.likedTracks.length > 0 ? store.likedTracks : store.trendingTracks}
        sourceLabel="Главная · Лента"
        emptyText={store.homeLoading ? "Загрузка ленты..." : "Лента пока пуста."}
      />
    </div>
  {/if}
</section>

<style>
  .home-page {
    display: flex;
    flex-direction: column;
    gap: 22px;
  }

  .hero-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }

  h1 {
    margin: 0;
    font-size: 24px;
    font-weight: 700;
  }

  h2 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
  }

  .muted {
    margin: 4px 0 0;
    color: var(--text-secondary);
    font-size: 13px;
  }

  .accent-btn {
    padding: 8px 18px;
    border-radius: var(--radius-pill);
    background: var(--accent);
    color: #fff;
    font-weight: 600;
    font-size: 13px;
  }

  .accent-btn:hover {
    background: var(--accent-hover);
  }

  .secondary-btn {
    padding: 7px 14px;
    border-radius: var(--radius-pill);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    color: var(--text-primary);
    font-size: 12.5px;
  }

  .secondary-btn:hover:not(:disabled) {
    border-color: var(--border-accent);
  }

  .guest-banner {
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-lg);
    padding: 22px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
  }

  .guest-banner p {
    margin: 6px 0 0;
    color: var(--text-secondary);
    font-size: 13px;
  }

  .section {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .cards-row {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: 152px;
    gap: 14px;
    overflow-x: auto;
    padding-bottom: 6px;
  }

  .sc-card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    text-align: left;
    padding: 8px;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    border: 1px solid transparent;
  }

  .sc-card:hover {
    border-color: var(--border-accent);
    background: var(--bg-surface-hover);
  }

  .card-cover {
    position: relative;
    width: 100%;
    aspect-ratio: 1 / 1;
    border-radius: 8px;
    overflow: hidden;
    background: var(--bg-elevated);
  }

  .card-cover img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .cover-fallback {
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--text-muted);
    font-size: 28px;
  }

  .play-badge {
    position: absolute;
    right: 8px;
    bottom: 8px;
    width: 30px;
    height: 30px;
    border-radius: 50%;
    background: var(--accent);
    color: #fff;
    font-size: 11px;
    display: flex;
    align-items: center;
    justify-content: center;
    opacity: 0;
    transition: opacity 120ms ease;
  }

  .sc-card:hover .play-badge {
    opacity: 1;
  }

  .card-title {
    font-size: 12.5px;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .card-sub {
    font-size: 11.5px;
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .list-section {
    min-height: 280px;
  }
</style>
