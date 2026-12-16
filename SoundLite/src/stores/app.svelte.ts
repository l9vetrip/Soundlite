import type {
  AuthState,
  NavRoute,
  NetworkConfig,
  QueueItem,
  Track,
  UserProfile,
} from "../types/models";
import { bridge } from "../services/tauriBridge";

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
  likedTracks = $state<Track[]>([]);
  recentTracks = $state<Track[]>([]);
  localTracks = $state<Track[]>([]);
  searchResults = $state<Track[]>([]);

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
        bridge
          .scGetLikes()
          .then((likes) => {
            this.likedTracks = likes;
            if (this.feedTracks.length === 0) {
              this.feedTracks = likes;
            }
          })
          .catch(() => {});
      }
    } catch {
      // Running outside Tauri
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

  playTrack(track: Track, sourceLabel: string) {
    if (track.access === "blocked") return;
    this.playbackError = "";
    const existingIdx = this.queue.findIndex((q) => q.track.id === track.id);
    if (existingIdx >= 0) {
      this.queueIndex = existingIdx;
    } else {
      this.queue = [...this.queue, { track, sourceLabel, addedAt: Date.now() }];
      this.queueIndex = this.queue.length - 1;
    }
    this.currentTrack = track;
    this.durationMs = track.durationMs;
    this.positionMs = 0;
    this.isPlaying = true;
    this.recentTracks = [track, ...this.recentTracks.filter((t) => t.id !== track.id)].slice(0, 50);

    if (track.access === "local" && track.localPath) {
      bridge.audioPlayLocal(track.localPath).catch((err) => {
        this.playbackError = String(err);
        this.isPlaying = false;
      });
    } else {
      bridge.scPlayTrack(track.id).catch((err) => {
        this.playbackError = String(err);
        this.isPlaying = false;
      });
    }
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
      this.currentTrack = next[index]?.track ?? next[0]?.track ?? null;
      this.queueIndex = this.currentTrack ? Math.min(index, next.length - 1) : -1;
      this.isPlaying = Boolean(this.currentTrack);
      if (!this.currentTrack) bridge.audioStop().catch(() => {});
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
    const nextIdx = this.shuffle
      ? Math.floor(Math.random() * this.queue.length)
      : (this.queueIndex + 1) % this.queue.length;
    this.playTrack(this.queue[nextIdx].track, this.queue[nextIdx].sourceLabel);
  }

  prevTrack() {
    if (this.queue.length === 0) return;
    const prevIdx = (this.queueIndex - 1 + this.queue.length) % this.queue.length;
    this.playTrack(this.queue[prevIdx].track, this.queue[prevIdx].sourceLabel);
  }

  togglePlay() {
    if (!this.currentTrack) return;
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
