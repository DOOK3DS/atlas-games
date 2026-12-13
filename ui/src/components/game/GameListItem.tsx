import { useState } from 'react';
import { Link } from 'react-router-dom';
import { Play, Heart, HeartOff, Star, Monitor, Cpu, Clock, MoreHorizontal, X } from 'lucide-react';
import { GameInfo } from '@/types';
import { getPlatformColor, getPlatformIcon, coverUrl } from '@/types';
import { invoke } from '@tauri-apps/api/core';
import { useStore } from '@/stores/useStore';
import { useToast } from '@/components/ui/Toaster';

interface GameListItemProps {
  game: GameInfo;
  onLaunch: (gameId: string, options?: { fullscreen?: boolean }) => Promise<void>;
}

export function GameListItem({ game, onLaunch }: GameListItemProps) {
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
    <article className="card-hover group flex items-center gap-4 p-3 min-h-[80px]">
      {/* Cover Thumbnail */}
      <Link to={`/game/${game.id}`} className="relative w-20 h-20 sm:w-24 sm:h-24 flex-shrink-0 rounded-lg overflow-hidden bg-arena-bgTerritory">
        {game.cover_hash ? (
          <img
            src={getCoverUrl()}
            alt={game.name}
            className="w-full h-full object-cover"
            loading="lazy"
          />
        ) : (
          <span className="text-3xl">{platformIcon}</span>
        )}
        <div className="absolute inset-0 bg-gradient-to-r from-arena-bg/60 to-transparent opacity-0 group-hover:opacity-100 transition-opacity" />
      </Link>

      {/* Platform Badge */}
      <div className="flex-shrink-0 w-20 text-center">
        <span 
          className="inline-block px-2 py-1 rounded text-xs font-medium text-white"
          style={{ backgroundColor: platformColor }}
        >
          {platformIcon} {game.platform.toUpperCase()}
        </span>
      </div>

      {/* Game Info */}
      <div className="flex-1 min-w-0">
        <Link to={`/game/${game.id}`} className="block">
          <h4 className="font-medium text-arena-text truncate group-hover:text-arena-accent transition-colors">
            {game.name}
          </h4>
          <p className="text-xs text-arena-textMuted truncate">{game.region || 'Região desconhecida'}</p>
        </Link>
        <div className="flex flex-wrap items-center gap-2 mt-1 text-xs">
          {game.favorite && <span className="badge badge-accent"><Star className="w-3 h-3 mr-1" /> Favorito</span>}
          {game.emulator && <span className="badge badge-warning"><Cpu className="w-3 h-3 mr-1" /> {game.emulator}</span>}
          {game.core && <span className="badge badge-info">Core: {game.core}</span>}
          {game.last_played && (
            <span className="text-arena-textMuted flex items-center gap-1">
              <Clock className="w-3 h-3" />
              {new Date(game.last_played).toLocaleDateString('pt-BR')}
            </span>
          )}
        </div>
      </div>

      {/* Actions */}
      <div className="flex items-center gap-2 flex-shrink-0">
        <button
          onClick={(e) => { e.preventDefault(); e.stopPropagation(); handleLaunch(false); }}
          className="btn-secondary p-2"
          title="Jogar"
        >
          <Play className="w-4 h-4" />
        </button>
        <button
          onClick={(e) => { e.preventDefault(); e.stopPropagation(); handleLaunch(true); }}
          className="btn-secondary p-2"
          title="Jogar em tela cheia"
        >
          <Monitor className="w-4 h-4" />
        </button>
        <button
          onClick={(e) => { e.preventDefault(); e.stopPropagation(); handleFavorite(); }}
          className={`p-2 rounded-lg transition-colors ${game.favorite ? 'text-red-400 bg-red-500/10' : 'text-arena-textMuted hover:text-red-400 hover:bg-red-500/10'}`}
          title={game.favorite ? 'Remover dos favoritos' : 'Adicionar aos favoritos'}
        >
          {game.favorite ? <Heart className="w-5 h-5 fill-current" /> : <HeartOff className="w-5 h-5" />}
        </button>

        {/* Menu */}
        <div className="relative">
          <button
            onClick={(e) => { e.stopPropagation(); setShowMenu(!showMenu); }}
            className="p-2 rounded-lg text-arena-textMuted hover:text-arena-text hover:bg-arena-bgTerritory transition-colors"
            aria-label="Mais opções"
          >
            <MoreHorizontal className="w-4 h-4" />
          </button>

          {showMenu && (
            <div className="absolute right-0 top-full mt-1 w-44 bg-arena-bgSecondary border border-arena-border rounded-lg shadow-lg py-1 z-10 animate-fade-in">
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
                Tela cheia
              </button>
              <hr className="my-1 border-arena-border" />
              <button
                onClick={(e) => { e.preventDefault(); handleFavorite(); setShowMenu(false); }}
                className="w-full px-3 py-2 text-left text-sm text-arena-text hover:bg-arena-bgTerritory flex items-center gap-2"
              >
                {game.favorite ? <HeartOff className="w-4 h-4" /> : <Heart className="w-4 h-4" />}
                {game.favorite ? 'Remover favorito' : 'Favoritar'}
              </button>
              <button
                onClick={(e) => { e.preventDefault(); handleRemove(); setShowMenu(false); }}
                className="w-full px-3 py-2 text-left text-sm text-arena-danger hover:bg-arena-danger/10 flex items-center gap-2"
              >
                <X className="w-4 h-4" />
                Remover
              </button>
            </div>
          )}
        </div>
      </div>
    </article>
  );
}