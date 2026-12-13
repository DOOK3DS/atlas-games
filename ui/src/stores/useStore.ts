import { create } from 'zustand';
import { persist, createJSONStorage } from 'zustand/middleware';
import { invoke } from '@tauri-apps/api/core';

export interface SettingsResponse {
  config: Config;
  hardware: HardwareInfo;
  /** O ARENA ao lado: se está aberto e se o Atlas está usando a biblioteca dele. */
  arena: { situacao: unknown; em_uso: boolean; na_pasta: boolean };
}

// Os formatos abaixo são os mesmos do Rust (crates/arena-core/src/config.rs e models/game.rs).
// Na 0.1 eles não batiam: a tela mandava campos que o Rust não conhecia e salvar apagava a configuração.
export interface Config {
  games: {
    library_paths: string[];
    auto_scan: boolean;
    show_hidden: boolean;
    /** Com o ARENA aberto, usar a biblioteca e o "Jogar" dele (as duas partes da mesma coisa). */
    use_arena: boolean;
  };
  emulator: {
    default_emulator: string;
    platforms: Record<string, EmulatorConfig>;
    cores_directory: string;
    assets_directory: string;
  };
  network: {
    player_name: string;
    relay_url: string;
    stun_servers: string[];
  };
  ui: {
    theme: string;
    language: string;
    minimize_on_launch: boolean;
    start_fullscreen: boolean;
    grid_view: boolean;
    show_fps: boolean;
  };
  hardware: {
    auto_detect: boolean;
    force_gpu_tier: number | null;
    /** "auto" ou o id de um filtro (none, pixel-perfect, fsr, catmull-rom, crt-leve, crt-geom, crt-royale). */
    shader: string;
  };
  web: {
    enable_http_server: boolean;
    port: number;
  };
}

export interface EmulatorConfig {
  emulator: string;
  core: string;
  fullscreen: boolean;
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
  hidden: boolean;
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

export interface GamePage {
  games: GameInfo[];
  total: number;
  page: number;
  page_size: number;
}

export interface LibraryNumbers {
  games: number;
  favorites: number;
  played: number;
  platforms: number;
}

interface AppState {
  // State
  config: Config | null;
  hardware: HardwareInfo | null;
  games: GameInfo[];
  total: number;
  page: number;
  pageSize: number;
  numbers: LibraryNumbers | null;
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
  loadNumbers: () => Promise<void>;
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
  sort_by?: string;
  sort_order?: string;
}

export interface LaunchOptions {
  fullscreen?: boolean;
}

export const useStore = create<AppState>()(
  persist(
    (set, get) => ({
      // Initial state
      config: null,
      hardware: null,
      games: [],
      total: 0,
      page: 1,
      pageSize: 50,
      numbers: null,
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
          const { sortBy, sortOrder } = get();
          const response = await invoke<GamePage>('get_games', { sort_by: sortBy, sort_order: sortOrder, ...params });
          set({ games: response.games, total: response.total, page: response.page, pageSize: response.page_size, loading: false });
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
      
      loadNumbers: async () => {
        try {
          // Contados no Rust: a 0.1 contava só os 8 jogos da primeira página.
          set({ numbers: await invoke<LibraryNumbers>('get_library_numbers') });
        } catch (e) {
          console.error('Failed to load numbers:', e);
        }
      },

      loadFavorites: async () => {
        try {
          const response = await invoke<GamePage>('get_games', { favorite_only: true, page_size: 50 });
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
        // Grava no banco (na 0.1 ficava só na tela: "TODO: Persist to backend") e confere a resposta.
        const favorite = await invoke<boolean>('toggle_favorite', { game_id: gameId });
        const { games, recentGames, favorites } = get();
        const marcar = (g: GameInfo) => g.id === gameId ? { ...g, favorite } : g;
        const game = games.find(g => g.id === gameId) ?? recentGames.find(g => g.id === gameId);
        set({
          games: games.map(marcar),
          recentGames: recentGames.map(marcar),
          favorites: favorite
            ? (game && !favorites.some(g => g.id === gameId) ? [...favorites, { ...game, favorite }] : favorites)
            : favorites.filter(g => g.id !== gameId),
        });
        get().loadNumbers();
      },

      launchGame: async (gameId: string, options = {}) => {
        try {
          await invoke('launch_game', { request: { game_id: gameId, ...options } });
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