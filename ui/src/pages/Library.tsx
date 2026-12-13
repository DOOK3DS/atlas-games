import { useEffect, useMemo, useState } from 'react';
import { useNavigate, useParams, useSearchParams } from 'react-router-dom';
import { 
  Search, Filter, Grid, List, ChevronDown, 
  Gamepad2, RefreshCw, FolderPlus
} from 'lucide-react';
import { useStore } from '@/stores/useStore';
import { GameCard } from '@/components/game/GameCard';
import { GameListItem } from '@/components/game/GameListItem';
import { PlatformFilter } from '@/components/game/PlatformFilter';
import { LoadingSkeleton } from '@/components/ui/LoadingPage';
import { getPlatformInfo, PLATFORMS } from '@/types';
import { invoke } from '@tauri-apps/api/core';
import { useToast } from '@/components/ui/Toaster';

export function Library() {
  const { platformId } = useParams<{ platformId?: string }>();
  const [searchParams, setSearchParams] = useSearchParams();
  const navigate = useNavigate();
  const {
    games, total, page, pageSize, loading, error, viewMode, sortBy, sortOrder,
    loadGames, loadNumbers, setSelectedPlatform, setViewMode, setSortBy, setSortOrder,
    launchGame
  } = useStore();
  const searchQuery = searchParams.get('search') || '';
  const { success, error: showError } = useToast();
  const [showFilters, setShowFilters] = useState(false);
  const [scanning, setScanning] = useState(false);

  // O console vem do endereço (/library/snes, pela página inicial) ou do filtro (?platform=snes).
  const platformFilter = platformId || searchParams.get('platform') || '';
  const platform = useMemo(() => platformFilter ? getPlatformInfo(platformFilter) : null, [platformFilter]);
  const totalPages = Math.max(1, Math.ceil(total / pageSize));

  const reload = () => loadGames({
    page: parseInt(searchParams.get('page') || '1') || 1,
    page_size: 50,
    search: searchQuery || undefined,
    platform: platformFilter || undefined,
    favorite_only: searchParams.get('favorite') === 'true',
  });

  // A busca, o console, a página e a ordem vão juntos ao Rust (na 0.1 a busca ignorava os filtros e a
  // ordem valia só para os 50 jogos da tela).
  useEffect(() => { reload(); }, [searchParams, platformFilter, sortBy, sortOrder]); // eslint-disable-line react-hooks/exhaustive-deps

  const goToPage = (n: number) => {
    const params = new URLSearchParams(searchParams);
    params.set('page', String(n));
    setSearchParams(params);
  };

  const handleSearch = (query: string) => {
    const params = new URLSearchParams(searchParams);
    if (query) params.set('search', query);
    else params.delete('search');
    params.set('page', '1');
    setSearchParams(params);
  };

  const handlePlatformChange = (platform: string | null) => {
    const params = new URLSearchParams(searchParams);
    if (platform) params.set('platform', platform);
    else params.delete('platform');
    params.set('page', '1');
    setSelectedPlatform(platform);
    // Sai de /library/<console> para o filtro valer.
    navigate(`/library?${params}`);
  };

  const handleSortChange = (newSortBy: typeof sortBy) => {
    if (newSortBy === sortBy) {
      setSortOrder(sortOrder === 'asc' ? 'desc' : 'asc');
    } else {
      setSortBy(newSortBy);
      setSortOrder('asc');
    }
  };

  const handleScan = async () => {
    setScanning(true);
    try {
      const found = await invoke<number>('scan_games', { request: { paths: [] } });
      success('Biblioteca atualizada', `${found} jogo(s) encontrado(s).`);
      reload();
      loadNumbers();
    } catch (e) {
      showError('Erro ao escanear', String(e));
    } finally {
      setScanning(false);
    }
  };

  const handleAddPath = async () => {
    try {
      const paths = await invoke<string[]>('pick_folder', { 
        request: { title: 'Selecionar pasta de jogos', multiple: true } 
      });
      if (paths.length === 0) return;
      for (const path of paths) {
        await invoke('add_game_path', { path });
      }
      success(`${paths.length} pasta(s) adicionada(s)`);
      reload();
      loadNumbers();
    } catch (e) {
      showError('Erro ao adicionar pasta', String(e));
    }
  };

  // Já vêm ordenados do Rust (crates/arena-games/src/library.rs).
  const sortedGames = games;

  const platformOptions = useMemo(() => [
    { value: '', label: 'Todas as plataformas' },
    ...PLATFORMS.map(p => ({ value: p.id, label: `${p.short_name} (${p.name})` }))
  ], []);

  return (
    <div className="space-y-6 animate-in">
      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold text-arena-text flex items-center gap-2">
            {platform ? (
              <>
                <span style={{ color: platform.color }}>{platform.icon}</span>
                {platform.name}
              </>
            ) : (
              <>
                <Gamepad2 className="w-6 h-6 text-arena-accent" />
                Biblioteca
              </>
            )}
          </h1>
          <p className="text-arena-textSecondary text-sm mt-1">
            {platform
              ? `${total} jogo(s) para ${platform.short_name}`
              : `${total} jogo(s) na biblioteca`}
          </p>
        </div>
        
        <div className="flex flex-wrap items-center gap-2">
          {/* Search */}
          <div className="relative flex-1 min-w-[200px] max-w-md">
            <Search className="absolute left-3 top-1/2 -translate-y-1/2 w-5 h-5 text-arena-textMuted" />
            <input
              type="search"
              placeholder="Buscar jogos..."
              defaultValue={searchQuery}
              onChange={(e) => handleSearch(e.target.value)}
              className="input pl-10"
              autoFocus
            />
          </div>

          {/* View Mode */}
          <div className="flex bg-arena-bgTerritory rounded-lg p-1 border border-arena-border">
            <button
              onClick={() => setViewMode('grid')}
              className={`p-2 rounded transition-colors ${viewMode === 'grid' ? 'bg-arena-bg text-arena-accent' : 'text-arena-textMuted hover:text-arena-text'}`}
              aria-label="Visualização em grade"
              aria-pressed={viewMode === 'grid'}
            >
              <Grid className="w-5 h-5" />
            </button>
            <button
              onClick={() => setViewMode('list')}
              className={`p-2 rounded transition-colors ${viewMode === 'list' ? 'bg-arena-bg text-arena-accent' : 'text-arena-textMuted hover:text-arena-text'}`}
              aria-label="Visualização em lista"
              aria-pressed={viewMode === 'list'}
            >
              <List className="w-5 h-5" />
            </button>
          </div>

          {/* Sort */}
          <div className="relative">
            <button
              onClick={() => setShowFilters(!showFilters)}
              className="btn-secondary gap-2"
            >
              <Filter className="w-4 h-4" />
              <span>Filtros</span>
              <ChevronDown className="w-4 h-4" />
            </button>
          </div>

          {/* Actions */}
          <button onClick={handleScan} disabled={scanning} className="btn-secondary gap-2">
            <RefreshCw className={`w-4 h-4 ${scanning ? 'animate-spin' : ''}`} />
            <span>{scanning ? 'Escaneando...' : 'Escanear'}</span>
          </button>
          <button onClick={handleAddPath} className="btn-secondary gap-2">
            <FolderPlus className="w-4 h-4" />
            <span>Adicionar pasta</span>
          </button>
        </div>
      </div>

      {/* Filters Panel */}
      {showFilters && (
        <div className="card p-4 animate-slide-down">
          <div className="grid grid-cols-2 md:grid-cols-4 lg:grid-cols-6 gap-4">
            <PlatformFilter
              value={platformFilter}
              onChange={handlePlatformChange}
              options={platformOptions}
            />
            <div>
              <label className="block text-xs font-medium text-arena-textMuted mb-1">Ordenar por</label>
              <select
                value={sortBy}
                onChange={(e) => handleSortChange(e.target.value as typeof sortBy)}
                className="input text-sm"
              >
                <option value="name">Nome</option>
                <option value="platform">Plataforma</option>
                <option value="recent">Mais recentes</option>
                <option value="playtime">Tempo de jogo</option>
                <option value="rating">Avaliação</option>
              </select>
            </div>
            <div>
              <label className="block text-xs font-medium text-arena-textMuted mb-1">Ordem</label>
              <select
                value={sortOrder}
                onChange={(e) => setSortOrder(e.target.value as 'asc' | 'desc')}
                className="input text-sm"
              >
                <option value="asc">Crescente</option>
                <option value="desc">Decrescente</option>
              </select>
            </div>
            <div className="flex items-end">
              <label className="flex items-center gap-2 cursor-pointer">
                <input
                  type="checkbox"
                  checked={searchParams.get('favorite') === 'true'}
                  onChange={(e) => {
                    const params = new URLSearchParams(searchParams);
                    if (e.target.checked) params.set('favorite', 'true');
                    else params.delete('favorite');
                    params.set('page', '1');
                    setSearchParams(params);
                  }}
                  className="w-4 h-4 rounded border-arena-border bg-arena-bgSecondary text-arena-accent focus:ring-arena-accent"
                />
                <span className="text-sm text-arena-text">Só favoritos</span>
              </label>
            </div>
          </div>
        </div>
      )}

      {/* Games Grid/List */}
      {error && (
        <div className="card p-6 text-center border-arena-danger/50 bg-red-500/10">
          <p className="text-arena-danger mb-4">{error}</p>
          <button onClick={reload} className="btn-primary">
            <RefreshCw className="w-4 h-4" />
            Tentar novamente
          </button>
        </div>
      )}

      {!error && games.length === 0 && !loading && (
        <div className="card p-12 text-center">
          <Gamepad2 className="w-16 h-16 text-arena-textMuted mx-auto mb-4" />
          <h3 className="text-xl font-medium text-arena-text mb-2">
            {searchQuery ? 'Nenhum jogo encontrado' : 'Biblioteca vazia'}
          </h3>
          <p className="text-arena-textSecondary mb-6 max-w-md mx-auto">
            {searchQuery 
              ? 'Tente alterar os termos de busca ou limpar os filtros'
              : 'Adicione pastas contendo seus jogos nas configurações para começar'}
          </p>
          {!searchQuery && (
            <button onClick={handleAddPath} className="btn-primary inline-flex items-center gap-2">
              <FolderPlus className="w-4 h-4" />
              Adicionar pasta de jogos
            </button>
          )}
        </div>
      )}

      {!error && games.length > 0 && (
        <div className={viewMode === 'grid' 
          ? 'grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-5 xl:grid-cols-6 gap-4' 
          : 'space-y-2'
        } role="list" aria-label="Lista de jogos">
          {viewMode === 'grid' ? (
            sortedGames.map((game) => (
              <GameCard key={game.id} game={game} onLaunch={launchGame} />
            ))
          ) : (
            sortedGames.map((game) => (
              <GameListItem key={game.id} game={game} onLaunch={launchGame} />
            ))
          )}
          {loading && Array.from({ length: 6 }).map((_, i) => (
            <LoadingSkeleton key={i} className={viewMode === 'grid' ? 'aspect-[3/4] rounded-xl' : 'h-20 rounded-lg'} />
          ))}
        </div>
      )}

      {/* Pagination */}
      {!error && totalPages > 1 && (
        <div className="flex items-center justify-center gap-2">
          <button className="btn-secondary" disabled={page <= 1 || loading} onClick={() => goToPage(page - 1)}>Anterior</button>
          <span className="px-4 text-arena-textSecondary">Página {page} de {totalPages}</span>
          <button className="btn-secondary" disabled={page >= totalPages || loading} onClick={() => goToPage(page + 1)}>Próxima</button>
        </div>
      )}
    </div>
  );
}