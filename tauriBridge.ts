import { invoke } from "@tauri-apps/api/core";
import type { NetworkConfig, Track, UserProfile } from "../types/models";

export interface CacheStats {
  files_count: number;
  total_bytes: number;
}

export interface AudioStatus {
  is_playing: boolean;
  position_ms: number;
  has_track: boolean;
  track_ended: boolean;
  generation: number;
}

export interface PlaylistItem {
  id: string;
  title: string;
  trackCount: number;
  artworkUrl?: string;
  tracks: Track[];
}

export interface HomeFeed {
  trending: Track[];
  likes: Track[];
  playlists: PlaylistItem[];
}

export interface EndpointCheck {
  name: string;
  contour: string;
  url: string;
  ok: boolean;
  usedFallback: boolean;
  latencyMs: number;
  statusCode?: number;
  errorReason?: string;
}

export interface DiagnosticsReport {
  checks: EndpointCheck[];
  summary: string;
}

interface LocalTrackDto {
  id: string;
  title: string;
  artist: string;
  duration_ms: number;
  local_path: string;
}

export const bridge = {
  dbGetKv: (key: string) => invoke<string | null>("db_get_kv", { key }),
  dbSetKv: (key: string, value: string) => invoke<void>("db_set_kv", { key, value }),
  dbAddSearchTerm: (term: string) => invoke<void>("db_add_search_term", { term }),
  dbGetSearchHistory: () => invoke<string[]>("db_get_search_history"),
  dbGetCacheStats: () => invoke<CacheStats>("db_get_cache_stats"),
  dbClearCache: () => invoke<void>("db_clear_cache"),

  audioPlayLocal: (path: string, generation: number) =>
    invoke<void>("audio_play_local", { path, generation }),
  audioPause: () => invoke<void>("audio_pause"),
  audioResume: () => invoke<void>("audio_resume"),
  audioStop: () => invoke<void>("audio_stop"),
  audioSetVolume: (volume: number) => invoke<void>("audio_set_volume", { volume }),
  audioSeek: (positionMs: number) => invoke<void>("audio_seek", { positionMs }),
  audioGetStatus: () => invoke<AudioStatus>("audio_get_status"),

  netSetConfig: (config: NetworkConfig) => invoke<void>("net_set_config", { config }),
  netGetConfig: () => invoke<NetworkConfig>("net_get_config"),
  netRunDiagnostics: () => invoke<DiagnosticsReport>("net_run_diagnostics"),

  scStartRelayOAuth: (relayUrl: string) =>
    invoke<UserProfile>("sc_start_relay_oauth", { relayUrl }),
  scStartOAuth: (clientId: string, clientSecret?: string) =>
    invoke<UserProfile>("sc_start_oauth", { clientId, clientSecret }),
  scRestoreSession: () => invoke<UserProfile | null>("sc_restore_session"),
  scLogout: () => invoke<void>("sc_logout"),
  scSearchTracks: (query: string) => invoke<Track[]>("sc_search_tracks", { query }),
  scGetLikes: () => invoke<Track[]>("sc_get_likes"),
  scGetHomeFeed: () => invoke<HomeFeed>("sc_get_home_feed"),
  scPlayTrack: (trackId: string, generation: number) =>
    invoke<void>("sc_play_track", { trackId, generation }),

  async scanLocalAudioDir(dirPath: string): Promise<Track[]> {
    const items = await invoke<LocalTrackDto[]>("scan_local_audio_dir", { dirPath });
    return items.map((item) => ({
      id: item.id,
      title: item.title,
      artist: item.artist,
      durationMs: item.duration_ms,
      access: "local" as const,
      localPath: item.local_path,
    }));
  },
};
