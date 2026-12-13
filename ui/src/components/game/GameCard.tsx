import { useState } from 'react';
import { Link } from 'react-router-dom';
import { Play, Heart, HeartOff, Star, Monitor, Cpu, MoreHorizontal, X, Clock } from 'lucide-react';
import { GameInfo } from '@/types';
import { getPlatformColor, getPlatformIcon, coverUrl } from '@/types';
import { invoke } from '@tauri-apps/api/core';
import { useStore } from '@/stores/useStore';
import { useToast } from '@/components/ui/Toaster';

interface GameCardProps {
  game: GameInfo;
  onLaunch: (gameId: string, options?: { fullscreen?: boolean }) => Promise<void>;
}

export function GameCard({ game, onLaunch }: GameCardProps) {
  const [hovered, setHovered] = useState(false);
  const [showMenu, setShowMenu] = useState(false);
  const { success, error: showError } = useToast();
  const platformColor = getPlatformColor(game.platform);
  const platformIcon = getPlatformIcon(game.platform);

  const handleLaunch = async (fullscreen = false) => {
    try {
      await onLaunch(game.id, { fullscreen });
    } catch (e) {
      showError('Erro ao iniciar', String(e));
    }
  };

  const handleFavorite = async () => {
    try {
      await useStore.getState().toggleFavorite(game.id);
      success(game.favorite ? 'Removido dos favoritos' : 'Adicionado aos favoritos');
    } catch (e) {
      showError('Erro', String(e));
    }
  };

  const handleRemove = async () => {
    // Esconde da lista: o arquivo do jogo continua no disco (nunca se apaga jogo).
    if (!confirm(`Esconder "${game.name}" da biblioteca? O arquivo continua na pasta.`)) return;
    try {
      await invoke('remove_game', { game_id: game.id });
      const { page, pageSize, loadGames, loadNumbers } = useStore.getState();
      loadGames({ page, page_size: pageSize });
      loadNumbers();
      success('Jogo escondido', 'Ele volta com "Mostrar jogos escondidos" nas configurações.');
    } catch (e) {
      showError('Erro ao remover', String(e));
    }
  };

  const getCoverUrl = () => coverUrl(game);

  return (
    <article 
      className="card-hover group relative flex flex-col h-full"
      onMouseEnter={() => setHovered(true)}
      onMouseLeave={() => { setHovered(false); setShowMenu(false); }}
      role="listitem"
    >
      {/* Cover Image */}
      <Link to={`/game/${game.id}`} className="relative aspect-[3/4] overflow-hidden bg-arena-bgTerritory">
        <div className="absolute inset-0 bg-gradient-to-t from-arena-bg/80 via-transparent to-transparent opacity-0 group-hover:opacity-100 transition-opacity duration-300" />
        
        {game.cover_hash ? (
          <img
            src={getCoverUrl()}
            alt={game.name}
            className="w-full h-full object-cover transition-transform duration-500 group-hover:scale-105"
            loading="lazy"
          />
        ) : (
          <div className="w-full h-full flex items-center justify-center">
            <span className="text-6xl opacity-50">{platformIcon}</span>
          </div>
        )}

        {/* Platform Badge */}
        <div className="absolute top-2 left-2">
          <span 
            className="px-2 py-0.5 rounded text-xs font-medium text-white"
            style={{ backgroundColor: platformColor }}
          >
            {platformIcon} {game.platform.toUpperCase()}
          </span>
        </div>

        {/* Favorite Button */}
        <button
          onClick={(e) => { e.preventDefault(); e.stopPropagation(); handleFavorite(); }}
          className="absolute top-2 right-2 p-1.5 rounded-full bg-arena-bg/90 backdrop-blur text-arena-textSecondary hover:text-red-400 hover:bg-arena-bg transition-colors opacity-0 group-hover:opacity-100"
          aria-label={game.favorite ? 'Remover dos favoritos' : 'Adicionar aos favoritos'}
        >
          {game.favorite ? <Heart className="w-5 h-5 fill-current" /> : <HeartOff className="w-5 h-5" />}
        </button>

        {/* Play Overlay */}
        {hovered && (
          <div className="absolute inset-0 flex items-center justify-center bg-arena-bg/60 backdrop-blur-sm opacity-0 group-hover:opacity-100 transition-opacity">
            <button
              onClick={(e) => { e.preventDefault(); e.stopPropagation(); handleLaunch(true); }}
              className="btn-primary px-8 py-3 text-lg scale-95 group-hover:scale-100 transition-transform"
            >
              <Play className="w-5 h-5" />
              <span>Jogar</span>
            </button>
          </div>
        )}

        {/* Status Badges */}
        <div className="absolute bottom-2 left-2 right-2 flex flex-wrap gap-1.5 justify-center opacity-0 group-hover:opacity-100 transition-opacity">
          {game.favorite && <span className="badge badge-accent"><Star className="w-3 h-3 mr-1" /> Favorito</span>}
          {game.play_count > 0 && (
            <span className="badge badge-info"><Monitor className="w-3 h-3 mr-1" /> {game.play_count}x jogado</span>
          )}
          {game.emulator && (
            <span className="badge badge-warning"><Cpu className="w-3 h-3 mr-1" /> {game.emulator}</span>
          )}
        </div>
      </Link>

      {/* Info */}
      <div className="p-4 flex-1 flex flex-col min-h-0">
        <Link to={`/game/${game.id}`} className="block">
          <h3 className="font-semibold text-arena-text truncate mb-1 group-hover:text-arena-accent transition-colors">
            {game.name}
          </h3>
          <p className="text-xs text-arena-textMuted truncate">{game.region || 'Região desconhecida'}</p>
        </Link>

        <div className="mt-auto pt-3 flex items-center justify-between border-t border-arena-border/50">
          <div className="flex items-center gap-2">
            {game.last_played && (
              <span className="text-xs text-arena-textMuted flex items-center gap-1">
                <Clock className="w-3 h-3" />
                {new Date(game.last_played).toLocaleDateString('pt-BR')}
              </span>
            )}
          </div>

          {/* Menu Button */}
          <div className="relative">
            <button
              onClick={(e) => { e.stopPropagation(); setShowMenu(!showMenu); }}
              className="p-1.5 rounded-lg text-arena-textMuted hover:text-arena-text hover:bg-arena-bgTerritory transition-colors"
              aria-label="Mais opções"
            >
              <MoreHorizontal className="w-4 h-4" />
            </button>

            {showMenu && (
              <div className="absolute right-0 top-full mt-1 w-40 bg-arena-bgSecondary border border-arena-border rounded-lg shadow-lg py-1 z-10 animate-fade-in">
                <button
                  onClick={(e) => { e.preventDefault(); handleLaunch(false); setShowMenu(false); }}
                  className="w-full px-3 py-2 text-left text-sm text-arena-text hover:bg-arena-bgTerritory flex items-center gap-2"
                >
                  <Play className="w-4 h-4" />
                  Jogar
                </button>
                <button
                  onClick={(e) => { e.preventDefault(); handleLaunch(true); setShowMenu(false); }}
                  className="w-full px-3 py-2 text-left text-sm text-arena-text hover:bg-arena-bgTerritory flex items-center gap-2"
                >
                  <Monitor className="w-4 h-4" />
                  Jogar em tela cheia
                </button>
                <hr className="my-1 border-arena-border" />
                <button
                  onClick={(e) => { e.preventDefault(); handleFavorite(); setShowMenu(false); }}
                  className="w-full px-3 py-2 text-left text-sm text-arena-text hover:bg-arena-bgTerritory flex items-center gap-2"
                >
                  {game.favorite ? <HeartOff className="w-4 h-4" /> : <Heart className="w-4 h-4" />}
                  {game.favorite ? 'Remover dos favoritos' : 'Adicionar aos favoritos'}
                </button>
                <button
                  onClick={(e) => { e.preventDefault(); handleRemove(); setShowMenu(false); }}
                  className="w-full px-3 py-2 text-left text-sm text-arena-danger hover:bg-arena-danger/10 flex items-center gap-2"
                >
                  <X className="w-4 h-4" />
                  Esconder da biblioteca
                </button>
              </div>
            )}
          </div>
        </div>
      </div>
    </article>
  );
}