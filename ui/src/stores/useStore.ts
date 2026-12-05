import { create } from 'zustand';
import { persist, createJSONStorage } from 'zustand/middleware';
import { invoke } from '@tauri-apps/api/core';

export interface SettingsResponse {
  config: Config;
  hardware: HardwareInfo;
}

export interface Config {
  games: {
    library_paths: string[];
    auto_scan: boolean;
    show_hidden: boolean;
  };
  emulator: {
    default_emulator: string;
    platforms: Record<string, EmulatorConfig>;
    cores_directory: string;
    assets_directory: string;
  };
  network: {
    relay_url: string;
    stun_servers: string[];
    enable_upnp: boolean;
    enable_nat_pmp: boolean;
  };
  ui: {
    theme: 'dark' | 'light' | 'system';
    language: string;
    minimize_on_launch: boolean;
    start_fullscreen: boolean;
    grid_view: boolean;
    show_fps: boolean;
  };
  hardware: {
    auto_detect: boolean;
    force_gpu_tier: number | null;
    shader_preload: boolean;
  };
  web: {
    enable_http_server: boolean;
    bind_address: string;
    port: number;
    cors_origins: string[];
  };
}

export interface EmulatorConfig {
  emulator: string;
  core: string;
  args: string[];
  env: Record<string, string>;
  fullscreen: boolean;
  viewport: { width: number; height: number } | null;
}

export interface HardwareInfo {
  cpu_name: string;
  cpu_cores: number;
  cpu_threads: number;
  gpu_name: string;
  gpu_vendor: string;
  gpu_memory_mb: number;
  total_memory_gb: number;
  available_memory_gb: number;
  hardware_score: number;
  os: string;
  arch: string;
}

export interface GameInfo {
  id: string;
  path: string;
  name: string;
  platform: string;
  region: string | null;
  developer: string | null;
  publisher: string | null;
  release_date: string | null;
  genre: string[] | null;
  players: number | null;
  description: string | null;
  cover_hash: string | null;
  screenshots: string[] | null;
  rating: number | null;
  favorite: boolean;
  play_count: number;
  last_played: string | null;
  total_playtime: number;
  file_size: number;
  checksum: string;
  emulator: string | null;
  core: string | null;
  tags: string[];
  created_at: string;
  updated_at: string;
}

interface AppState {
  // State
  config: Config | null;
  hardware: HardwareInfo | null;
  games: GameInfo[];
  recentGames: GameInfo[];
  favorites: GameInfo[];
  loading: boolean;
  error: string | null;
  
  // UI State
  sidebarOpen: boolean;
  searchQuery: string;
  selectedPlatform: string | null;
  viewMode: 'grid' | 'list';
  sortBy: 'name' | 'platform' | 'recent' | 'playtime' | 'rating';
  sortOrder: 'asc' | 'desc';
  
  // Actions
  loadConfig: () => Promise<void>;
  loadHardware: () => Promise<void>;
  loadGames: (params?: GameListParams) => Promise<void>;
  loadRecentGames: () => Promise<void>;
  loadFavorites: () => Promise<void>;
  searchGames: (query: string) => Promise<void>;
  setSidebarOpen: (open: boolean) => void;
  setSearchQuery: (query: string) => void;
  setSelectedPlatform: (platform: string | null) => void;
  setViewMode: (mode: 'grid' | 'list') => void;
  setSortBy: (sort: AppState['sortBy']) => void;
  setSortOrder: (order: 'asc' | 'desc') => void;
  toggleFavorite: (gameId: string) => Promise<void>;
  launchGame: (gameId: string, options?: LaunchOptions) => Promise<void>;
}

export interface GameListParams {
  page?: number;
  page_size?: number;
  search?: string;
  platform?: string;
  favorite_only?: boolean;
}

export interface LaunchOptions {
  emulator_override?: string;
  core_override?: string;
  fullscreen?: boolean;
  netplay_session?: string;
}

export const useStore = create<AppState>()(
  persist(
    (set, get) => ({
      // Initial state
      config: null,
      hardware: null,
      games: [],
      recentGames: [],
      favorites: [],
      loading: false,
      error: null,
      
      sidebarOpen: true,
      searchQuery: '',
      selectedPlatform: null,
      viewMode: 'grid',
      sortBy: 'name',
      sortOrder: 'asc',
      
      // Actions
      loadConfig: async () => {
        set({ loading: true, error: null });
        try {
          const response = await invoke<SettingsResponse>('get_settings');
          set({ config: response.config, hardware: response.hardware, loading: false });
        } catch (e) {
          set({ error: String(e), loading: false });
        }
      },
      
      loadHardware: async () => {
        try {
          const hardware = await invoke<HardwareInfo>('get_hardware_info');
          set({ hardware });
        } catch (e) {
          console.error('Failed to load hardware:', e);
        }
      },
      
      loadGames: async (params: GameListParams = {}) => {
        set({ loading: true, error: null });
        try {
          const response = await invoke<{ games: GameInfo[]; total: number; page: number; page_size: number }>('get_games', params as any);
          set({ games: response.games, loading: false });
        } catch (e) {
          set({ error: String(e), loading: false });
        }
      },
      
      loadRecentGames: async () => {
        try {
          const games = await invoke<GameInfo[]>('get_recent_games', { limit: 10 });
          set({ recentGames: games });
        } catch (e) {
          console.error('Failed to load recent games:', e);
        }
      },
      
      loadFavorites: async () => {
        try {
          const response = await invoke<{ games: GameInfo[]; total: number }>('get_games', { favorite_only: true, page_size: 50 } as any);
          set({ favorites: response.games });
        } catch (e) {
          console.error('Failed to load favorites:', e);
        }
      },
      
      searchGames: async (query: string) => {
        set({ searchQuery: query });
        await get().loadGames({ search: query });
      },
      
      setSidebarOpen: (open: boolean) => set({ sidebarOpen: open }),
      setSearchQuery: (query: string) => set({ searchQuery: query }),
      setSelectedPlatform: (platform: string | null) => set({ selectedPlatform: platform }),
      setViewMode: (mode: 'grid' | 'list') => set({ viewMode: mode }),
      setSortBy: (sortBy: AppState['sortBy']) => set({ sortBy }),
      setSortOrder: (sortOrder: 'asc' | 'desc') => set({ sortOrder }),
      
      toggleFavorite: async (gameId: string) => {
        // Optimistic update
        const { games, favorites } = get();
        const game = games.find(g => g.id === gameId);
        if (!game) return;
        
        const newFavorite = !game.favorite;
        set({
          games: games.map(g => g.id === gameId ? { ...g, favorite: newFavorite } : g),
          favorites: newFavorite 
            ? [...favorites, { ...game, favorite: true }]
            : favorites.filter(g => g.id !== gameId),
        });
        
        // TODO: Persist to backend
      },
      
      launchGame: async (gameId: string, options = {}) => {
        try {
          await invoke('launch_game', { 
            request: { 
              game_id: gameId, 
              ...options 
            } 
          });
        } catch (e) {
          set({ error: String(e) });
          throw e;
        }
      },
    }),
    {
      name: 'arena-ui-store',
      storage: createJSONStorage(() => localStorage),
      partialize: (state) => ({
        sidebarOpen: state.sidebarOpen,
        viewMode: state.viewMode,
        sortBy: state.sortBy,
        sortOrder: state.sortOrder,
        selectedPlatform: state.selectedPlatform,
      }),
    }
  )
);