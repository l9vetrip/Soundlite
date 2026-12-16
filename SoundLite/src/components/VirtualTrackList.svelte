<script lang="ts">
  import type { Track } from "../types/models";
  import { store } from "../stores/app.svelte";

  interface Props {
    tracks: Track[];
    sourceLabel: string;
    emptyText?: string;
  }

  let { tracks, sourceLabel, emptyText = "Треков пока нет" }: Props = $props();

  const ROW_HEIGHT = 54;
  const OVERSCAN = 5;

  let containerEl: HTMLDivElement | undefined = $state();
  let scrollTop = $state(0);
  let viewportHeight = $state(480);

  let totalHeight = $derived(tracks.length * ROW_HEIGHT);
  let startIndex = $derived(Math.max(0, Math.floor(scrollTop / ROW_HEIGHT) - OVERSCAN));
  let visibleCount = $derived(Math.ceil(viewportHeight / ROW_HEIGHT) + OVERSCAN * 2);
  let endIndex = $derived(Math.min(tracks.length, startIndex + visibleCount));
  let visibleTracks = $derived(tracks.slice(startIndex, endIndex));

  function onScroll() {
    if (!containerEl) return;
    scrollTop = containerEl.scrollTop;
    viewportHeight = containerEl.clientHeight || 480;
  }

  function formatDuration(ms: number): string {
    const totalSec = Math.max(0, Math.floor(ms / 1000));
    const m = Math.floor(totalSec / 60);
    const s = totalSec % 60;
    return `${m}:${s.toString().padStart(2, "0")}`;
  }

  function formatCompact(n?: number): string {
    if (!n) return "—";
    if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M`;
    if (n >= 1_000) return `${(n / 1_000).toFixed(1)}K`;
    return `${n}`;
  }
</script>

{#if tracks.length === 0}
  <div class="empty-box">{emptyText}</div>
{:else}
  <div
    class="vlist-viewport"
    bind:this={containerEl}
    onscroll={onScroll}
    role="list"
    aria-label={sourceLabel}
  >
    <div class="vlist-spacer" style="height: {totalHeight}px;">
      <div class="vlist-window" style="transform: translateY({startIndex * ROW_HEIGHT}px);">
        {#each visibleTracks as track, i (track.id)}
          {@const index = startIndex + i}
          {@const active = store.currentTrack?.id === track.id}
          <div
            class="track-row"
            class:active
            class:blocked={track.access === "blocked"}
            role="listitem"
            ondblclick={() => store.playTrack(track, sourceLabel)}
          >
            <span class="col-num">{active && store.isPlaying ? "▶" : index + 1}</span>

            <button
              class="col-main"
              onclick={() => store.playTrack(track, sourceLabel)}
              disabled={track.access === "blocked"}
            >
              {#if track.artworkUrl}
                <img
                  class="thumb"
                  src={track.artworkUrl}
                  alt=""
                  loading="lazy"
                  decoding="async"
                />
              {:else}
                <span class="thumb thumb-fallback">♪</span>
              {/if}

              <span class="meta">
                <span class="title">{track.title}</span>
                <span class="artist">{track.artist}</span>
              </span>
            </button>

            <span class="col-badge">
              {#if track.access === "preview"}
                <span class="tag tag-preview">Preview</span>
              {:else if track.access === "blocked"}
                <span class="tag tag-blocked">Go+ / Ограничен</span>
              {:else if track.access === "local"}
                <span class="tag tag-local">Локальный</span>
              {/if}
            </span>

            <span class="col-stat">{formatCompact(track.playbackCount)}</span>
            <span class="col-stat">{formatCompact(track.likesCount)}</span>
            <span class="col-dur">{formatDuration(track.durationMs)}</span>

            <button
              class="col-action"
              title="Добавить в очередь"
              aria-label="Добавить в очередь"
              onclick={() => store.enqueueTrack(track, sourceLabel)}
              disabled={track.access === "blocked"}
            >
              +
            </button>
          </div>
        {/each}
      </div>
    </div>
  </div>
{/if}

<style>
  .vlist-viewport {
    height: 100%;
    max-height: calc(100vh - 280px);
    overflow-y: auto;
    position: relative;
  }

  .vlist-spacer {
    position: relative;
    width: 100%;
  }

  .vlist-window {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
  }

  .track-row {
    height: 54px;
    display: grid;
    grid-template-columns: 32px minmax(0, 1fr) auto 68px 68px 52px 32px;
    align-items: center;
    gap: 10px;
    padding: 0 10px;
    border-radius: var(--radius-sm);
  }

  .track-row:hover {
    background: var(--bg-surface);
  }

  .track-row.active {
    background: var(--accent-soft);
  }

  .track-row.blocked {
    opacity: 0.5;
  }

  .col-num {
    text-align: center;
    font-size: 12px;
    color: var(--text-muted);
    font-variant-numeric: tabular-nums;
  }

  .track-row.active .col-num {
    color: var(--accent);
  }

  .col-main {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
    text-align: left;
  }

  .thumb {
    width: 38px;
    height: 38px;
    border-radius: 5px;
    object-fit: cover;
    flex-shrink: 0;
    background: var(--bg-elevated);
  }

  .thumb-fallback {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--text-muted);
  }

  .meta {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .title {
    font-size: 13px;
    font-weight: 500;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .artist {
    font-size: 12px;
    color: var(--text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .tag {
    font-size: 10px;
    padding: 2px 6px;
    border-radius: var(--radius-pill);
    border: 1px solid var(--border-subtle);
    color: var(--text-secondary);
  }

  .tag-preview {
    border-color: var(--warning);
    color: var(--warning);
  }

  .tag-blocked {
    border-color: var(--danger);
    color: var(--danger);
  }

  .col-stat,
  .col-dur {
    font-size: 12px;
    color: var(--text-secondary);
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .col-action {
    width: 26px;
    height: 26px;
    border-radius: 50%;
    color: var(--text-secondary);
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .col-action:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .empty-box {
    padding: 32px 16px;
    text-align: center;
    color: var(--text-muted);
    border: 1px dashed var(--border-subtle);
    border-radius: var(--radius-md);
  }
</style>
