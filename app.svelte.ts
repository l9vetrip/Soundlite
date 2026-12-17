import type {
  AuthState,
  NavRoute,
  NetworkConfig,
  QueueItem,
  Track,
  UserProfile,
} from "../types/models";
import { bridge, type PlaylistItem } from "../services/tauriBridge";

export interface UiSettings {
  theme: "dark-orange" | "amoled-orange" | "slate-orange";
  uiScale: number;
  minimizeToTray: boolean;
  autostart: boolean;
  reduceMotion: boolean;
  streamQuality: "high" | "standard";
  equalizerEnabled: boolean;
  cacheLimitMb: number;
}

class AppStore {
  route = $state<NavRoute>("home");
  history = $state<NavRoute[]>(["home"]);
  historyIndex = $state(0);

  searchQuery = $state("");
  searchHistory = $state<string[]>([]);
  searchError = $state("");
  searchLoading = $state(false);
  playbackError = $state("");
  isLoadingTrack = $state(false);
  playGeneration = $state(0);
  queueOpen = $state(false);
  authModalOpen = $state(false);
  miniPlayer = $state(false);

  auth = $state<AuthState>({
    isAuthenticated: false,
    clientIdConfigured: false,
  });

  profile = $state<UserProfile | null>(null);

  currentTrack = $state<Track | null>(null);
  isPlaying = $state(false);
  positionMs = $state(0);
  durationMs = $state(0);
  volume = $state(0.8);
  shuffle = $state(false);
  repeat = $state<"off" | "all" | "one">("off");

  queue = $state<QueueItem[]>([]);
  queueIndex = $state(-1);

  feedTracks = $state<Track[]>([]);
  trendingTracks = $state<Track[]>([]);
  playlists = $state<PlaylistItem[]>([]);
  likedTracks = $state<Track[]>([]);
  recentTracks = $state<Track[]>([]);
  localTracks = $state<Track[]>([]);
  searchResults = $state<Track[]>([]);
  homeLoading = $state(false);

  network = $state<NetworkConfig>({
    proxyMode: "system",
    customProxyUrl: "",
    dohEnabled: true,
    dohUrl: "https://1.1.1.1/dns-query",
    fallbackApiBase: "",
    fallbackMediaBase: "",
    timeoutMs: 8000,
  });

  settings = $state<UiSettings>({
    theme: "dark-orange",
    uiScale: 1,
    minimizeToTray: true,
    autostart: false,
    reduceMotion: true,
    streamQuality: "high",
    equalizerEnabled: false,
    cacheLimitMb: 300,
  });

  async hydrateFromDb() {
    try {
      const [savedSettings, savedNet, history] = await Promise.all([
        bridge.dbGetKv("ui_settings"),
        bridge.dbGetKv("network_config"),
        bridge.dbGetSearchHistory(),
      ]);
      if (savedSettings) {
        this.settings = { ...this.settings, ...JSON.parse(savedSettings) };
      }
      if (savedNet) {
        this.network = { ...this.network, ...JSON.parse(savedNet) };
        await bridge.netSetConfig(this.network);
      }
      if (history.length > 0) {
        this.searchHistory = history;
      }

      const restored = await bridge.scRestoreSession();
      if (restored) {
        this.profile = restored;
        this.auth = {
          isAuthenticated: true,
          username: restored.username,
          avatarUrl: restored.avatarUrl,
          clientIdConfigured: true,
        };
        this.loadHomeFeed();
      }
    } catch {
      // Running outside Tauri
    }
  }

  async loadHomeFeed() {
    if (!this.auth.isAuthenticated) return;
    this.homeLoading = true;
    try {
      const feed = await bridge.scGetHomeFeed();
      this.trendingTracks = feed.trending;
      this.likedTracks = feed.likes;
      this.playlists = feed.playlists;
      this.feedTracks = feed.likes.length > 0 ? feed.likes : feed.trending;
    } catch {
      bridge
        .scGetLikes()
        .then((likes) => {
          this.likedTracks = likes;
          this.feedTracks = likes;
        })
        .catch(() => {});
    } finally {
      this.homeLoading = false;
    }
  }

  async persistSettings() {
    try {
      await bridge.dbSetKv("ui_settings", JSON.stringify(this.settings));
      await bridge.dbSetKv("network_config", JSON.stringify(this.network));
    } catch {
      // ignore outside Tauri
    }
  }

  async logout() {
    await bridge.scLogout().catch(() => {});
    this.profile = null;
    this.auth = { isAuthenticated: false, clientIdConfigured: false };
    this.likedTracks = [];
    this.feedTracks = [];
    this.trendingTracks = [];
    this.playlists = [];
  }

  async executeSearch(query: string) {
    const q = query.trim();
    if (!q) return;
    this.searchQuery = q;
    this.addSearchHistory(q);
    this.searchLoading = true;
    this.searchError = "";
    try {
      this.searchResults = await bridge.scSearchTracks(q);
    } catch (err) {
      this.searchError = String(err);
      this.searchResults = [];
    } finally {
      this.searchLoading = false;
    }
  }

  get canGoBack(): boolean {
    return this.historyIndex > 0;
  }

  get canGoForward(): boolean {
    return this.historyIndex < this.history.length - 1;
  }

  navigate(target: NavRoute) {
    if (this.route === target) return;
    const nextHistory = this.history.slice(0, this.historyIndex + 1);
    nextHistory.push(target);
    this.history = nextHistory;
    this.historyIndex = nextHistory.length - 1;
    this.route = target;
  }

  goBack() {
    if (!this.canGoBack) return;
    this.historyIndex -= 1;
    this.route = this.history[this.historyIndex];
  }

  goForward() {
    if (!this.canGoForward) return;
    this.historyIndex += 1;
    this.route = this.history[this.historyIndex];
  }

  addSearchHistory(term: string) {
    const clean = term.trim();
    if (!clean) return;
    this.searchHistory = [clean, ...this.searchHistory.filter((q) => q !== clean)].slice(0, 12);
    bridge.dbAddSearchTerm(clean).catch(() => {});
  }

  playQueueWithList(tracks: Track[], startIndex: number, sourceLabel: string) {
    const playable = tracks.filter((t) => t.access !== "blocked");
    if (playable.length === 0) return;
    this.queue = playable.map((track) => ({ track, sourceLabel, addedAt: Date.now() }));
    const target = tracks[startIndex];
    const idx = target ? playable.findIndex((t) => t.id === target.id) : 0;
    this.playAtIndex(idx >= 0 ? idx : 0);
  }

  playAtIndex(index: number) {
    if (index < 0 || index >= this.queue.length) return;
    const item = this.queue[index];
    this.queueIndex = index;
    this.startTrackInternal(item.track);
  }

  playTrack(track: Track, sourceLabel: string) {
    if (track.access === "blocked") return;
    const existingIdx = this.queue.findIndex((q) => q.track.id === track.id);
    if (existingIdx >= 0) {
      this.queueIndex = existingIdx;
    } else {
      this.queue = [...this.queue, { track, sourceLabel, addedAt: Date.now() }];
      this.queueIndex = this.queue.length - 1;
    }
    this.startTrackInternal(track);
  }

  private startTrackInternal(track: Track) {
    const gen = this.playGeneration + 1;
    this.playGeneration = gen;
    this.playbackError = "";
    this.isLoadingTrack = true;
    this.currentTrack = track;
    this.durationMs = track.durationMs;
    this.positionMs = 0;
    this.isPlaying = false;
    this.recentTracks = [track, ...this.recentTracks.filter((t) => t.id !== track.id)].slice(0, 50);

    const promise =
      track.access === "local" && track.localPath
        ? bridge.audioPlayLocal(track.localPath, gen)
        : bridge.scPlayTrack(track.id, gen);

    promise
      .then(() => {
        if (this.playGeneration !== gen) return;
        this.isLoadingTrack = false;
        this.isPlaying = true;
      })
      .catch((err) => {
        if (this.playGeneration !== gen) return;
        this.isLoadingTrack = false;
        this.isPlaying = false;
        this.playbackError = String(err);
      });
  }

  enqueueTrack(track: Track, sourceLabel: string) {
    if (track.access === "blocked") return;
    this.queue = [...this.queue, { track, sourceLabel, addedAt: Date.now() }];
  }

  removeQueueItem(index: number) {
    if (index < 0 || index >= this.queue.length) return;
    const next = this.queue.filter((_, i) => i !== index);
    this.queue = next;
    if (index === this.queueIndex) {
      if (next.length === 0) {
        this.currentTrack = null;
        this.queueIndex = -1;
        this.isPlaying = false;
        this.isLoadingTrack = false;
        bridge.audioStop().catch(() => {});
      } else {
        this.playAtIndex(Math.min(index, next.length - 1));
      }
    } else if (index < this.queueIndex) {
      this.queueIndex -= 1;
    }
  }

  moveQueueItem(from: number, to: number) {
    if (to < 0 || to >= this.queue.length || from === to) return;
    const copy = [...this.queue];
    const [item] = copy.splice(from, 1);
    copy.splice(to, 0, item);
    this.queue = copy;
    if (this.queueIndex === from) this.queueIndex = to;
  }

  nextTrack() {
    if (this.queue.length === 0) return;
    if (this.repeat === "one" && this.queueIndex >= 0) {
      this.playAtIndex(this.queueIndex);
      return;
    }
    const nextIdx = this.shuffle
      ? Math.floor(Math.random() * this.queue.length)
      : (this.queueIndex + 1) % this.queue.length;
    this.playAtIndex(nextIdx);
  }

  prevTrack() {
    if (this.queue.length === 0) return;
    if (this.positionMs > 4000) {
      this.seekTo(0);
      return;
    }
    const prevIdx = (this.queueIndex - 1 + this.queue.length) % this.queue.length;
    this.playAtIndex(prevIdx);
  }

  togglePlay() {
    if (!this.currentTrack || this.isLoadingTrack) return;
    this.isPlaying = !this.isPlaying;
    if (this.isPlaying) {
      bridge.audioResume().catch(() => {});
    } else {
      bridge.audioPause().catch(() => {});
    }
  }

  setVolume(val: number) {
    this.volume = Math.max(0, Math.min(1, val));
    bridge.audioSetVolume(this.volume).catch(() => {});
  }

  seekTo(ms: number) {
    this.positionMs = ms;
    bridge.audioSeek(ms).catch(() => {});
  }

  cycleRepeat() {
    this.repeat = this.repeat === "off" ? "all" : this.repeat === "all" ? "one" : "off";
  }
}

export const store = new AppStore();
