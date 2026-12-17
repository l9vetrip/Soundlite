export type NavRoute =
  | "home"
  | "search"
  | "library"
  | "history"
  | "likes"
  | "profile"
  | "settings";

export type TrackAccess = "playable" | "preview" | "blocked" | "local";

export interface ArtistSummary {
  id: number;
  username: string;
  permalinkUrl?: string;
  avatarUrl?: string;
}

export interface Track {
  id: string;
  title: string;
  artist: string;
  artistId?: number;
  durationMs: number;
  artworkUrl?: string;
  permalinkUrl?: string;
  playbackCount?: number;
  likesCount?: number;
  access: TrackAccess;
  localPath?: string;
}

export interface QueueItem {
  track: Track;
  sourceLabel: string;
  addedAt: number;
}

export interface UserProfile {
  id: number;
  username: string;
  fullName?: string;
  city?: string;
  description?: string;
  avatarUrl?: string;
  followersCount: number;
  followingsCount: number;
  trackCount: number;
  likesCount: number;
  createdAt?: string;
}

export interface AuthState {
  isAuthenticated: boolean;
  username?: string;
  avatarUrl?: string;
  clientIdConfigured: boolean;
}

export interface NetworkConfig {
  proxyMode: "system" | "direct" | "custom";
  customProxyUrl: string;
  dohEnabled: boolean;
  dohUrl: string;
  fallbackApiBase: string;
  fallbackMediaBase: string;
  timeoutMs: number;
}
