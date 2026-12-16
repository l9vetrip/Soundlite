<script lang="ts">
  import { onMount } from "svelte";
  import { store } from "../stores/app.svelte";
  import { bridge } from "../services/tauriBridge";

  onMount(() => {
    // Poll audio position at most 2 times per second and only while playing
    const timer = setInterval(() => {
      if (!store.isPlaying) return;
      bridge
        .audioGetStatus()
        .then((st) => {
          store.positionMs = st.position_ms;
          if (!st.is_playing && st.has_track && store.durationMs > 0 && st.position_ms > 0) {
            store.nextTrack();
          }
        })
        .catch(() => {});
    }, 500);
    return () => clearInterval(timer);
  });

  function formatTime(ms: number): string {
    const sec = Math.max(0, Math.floor(ms / 1000));
    const m = Math.floor(sec / 60);
    const s = sec % 60;
    return `${m}:${s.toString().padStart(2, "0")}`;
  }

  let progressPct = $derived(
    store.durationMs > 0 ? Math.min(100, (store.positionMs / store.durationMs) * 100) : 0
  );

  function onSeek(e: MouseEvent) {
    if (!store.currentTrack || store.durationMs <= 0) return;
    const rect = (e.currentTarget as HTMLDivElement).getBoundingClientRect();
    const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    store.seekTo(Math.floor(ratio * store.durationMs));
  }

  function onVolumeInput(e: Event) {
    const val = Number((e.currentTarget as HTMLInputElement).value);
    store.setVolume(val);
  }
</script>

<footer class="player-bar">
  <div class="player-top">
    <div class="player-track">
      {#if store.currentTrack?.artworkUrl}
        <img
          class="cover-img"
          src={store.currentTrack.artworkUrl}
          alt={store.currentTrack.title}
        />
      {:else}
        <div class="cover-placeholder" aria-hidden="true">♪</div>
      {/if}
      <div class="track-meta">
        <div class="track-title">
          {store.currentTrack ? store.currentTrack.title : "Трек не выбран"}
        </div>
        <div class="track-artist">
          {store.currentTrack ? store.currentTrack.artist : "SoundLite"}
        </div>
      </div>
    </div>

    <div class="player-controls">
      <button
        class="ctrl-btn"
        class:accent={store.shuffle}
        title="Перемешать"
        aria-label="Перемешать"
        onclick={() => (store.shuffle = !store.shuffle)}
      >
        ⇄
      </button>
      <button
        class="ctrl-btn"
        title="Предыдущий трек"
        aria-label="Предыдущий трек"
        onclick={() => store.prevTrack()}
      >
        ⏮
      </button>
      <button
        class="play-btn"
        title={store.isPlaying ? "Пауза" : "Воспроизвести"}
        aria-label={store.isPlaying ? "Пауза" : "Воспроизвести"}
        onclick={() => store.togglePlay()}
      >
        {store.isPlaying ? "❚❚" : "▶"}
      </button>
      <button
        class="ctrl-btn"
        title="Следующий трек"
        aria-label="Следующий трек"
        onclick={() => store.nextTrack()}
      >
        ⏭
      </button>
      <button
        class="ctrl-btn"
        class:accent={store.repeat !== "off"}
        title="Повтор"
        aria-label="Повтор"
        onclick={() => store.cycleRepeat()}
      >
        {store.repeat === "one" ? "↻1" : "↻"}
      </button>
    </div>

    <div class="player-right">
      <button
        class="ctrl-btn"
        class:accent={store.queueOpen}
        title="Очередь воспроизведения"
        aria-label="Очередь воспроизведения"
        onclick={() => (store.queueOpen = !store.queueOpen)}
      >
        ☰
      </button>
      <div class="volume-wrap">
        <span class="vol-icon" aria-hidden="true">🔊</span>
        <input
          class="vol-slider"
          type="range"
          min="0"
          max="1"
          step="0.02"
          value={store.volume}
          oninput={onVolumeInput}
          aria-label="Громкость"
        />
      </div>
    </div>
  </div>

  <div class="player-progress">
    <span class="time-label">{formatTime(store.positionMs)}</span>
    <div
      class="progress-track"
      role="slider"
      tabindex="0"
      aria-label="Позиция воспроизведения"
      aria-valuemin={0}
      aria-valuemax={store.durationMs}
      aria-valuenow={store.positionMs}
      onclick={onSeek}
      onkeydown={() => {}}
    >
      <div class="progress-fill" style="width: {progressPct}%"></div>
    </div>
    <span class="time-label">{formatTime(store.durationMs)}</span>
  </div>
</footer>

<style>
  .player-bar {
    background: var(--bg-surface);
    border-top: 1px solid var(--border-subtle);
    padding: 8px 16px;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 6px;
  }

  .player-top {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    gap: 12px;
  }

  .player-track {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }

  .cover-img,
  .cover-placeholder {
    width: 40px;
    height: 40px;
    border-radius: var(--radius-sm);
    flex-shrink: 0;
  }

  .cover-img {
    object-fit: cover;
  }

  .cover-placeholder {
    background: var(--bg-elevated);
    border: 1px solid var(--border-subtle);
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--text-muted);
  }

  .track-meta {
    min-width: 0;
  }

  .track-title {
    font-size: 13px;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .track-artist {
    font-size: 12px;
    color: var(--text-secondary);
  }

  .player-controls {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .ctrl-btn {
    width: 28px;
    height: 28px;
    border-radius: 50%;
    color: var(--text-secondary);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-size: 13px;
  }

  .ctrl-btn:hover {
    color: var(--text-primary);
    background: var(--bg-surface-hover);
  }

  .ctrl-btn.accent {
    color: var(--accent);
  }

  .play-btn {
    width: 34px;
    height: 34px;
    border-radius: 50%;
    background: var(--text-primary);
    color: #0e0e10;
    font-size: 13px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .play-btn:hover {
    background: var(--accent);
    color: #fff;
  }

  .player-right {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 10px;
  }

  .volume-wrap {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .vol-icon {
    font-size: 12px;
    color: var(--text-secondary);
  }

  .vol-slider {
    width: 78px;
    accent-color: var(--accent);
    cursor: pointer;
  }

  .player-progress {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .time-label {
    font-size: 11px;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  .progress-track {
    flex: 1;
    height: 5px;
    border-radius: 3px;
    background: #2c2c34;
    overflow: hidden;
    cursor: pointer;
  }

  .progress-fill {
    height: 100%;
    background: var(--accent);
  }
</style>
