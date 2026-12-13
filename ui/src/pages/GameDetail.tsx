import { useEffect, useState } from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import { 
  Play, Heart, HeartOff, Star, Monitor, Cpu, 
  ArrowLeft, Clock, Calendar, User, Tag, Globe, 
  Settings, Shield, 
  Image, ExternalLink, Gamepad2, Users, Database
} from 'lucide-react';
import { useStore } from '@/stores/useStore';
import { getPlatformInfo, getPlatformColor, getPlatformIcon, coverUrl as coverOf } from '@/types';
import type { GameDetails, GameSettings } from '@/types';
import { invoke } from '@tauri-apps/api/core';
import { useToast } from '@/components/ui/Toaster';
import { LoadingSkeleton } from '@/components/ui/LoadingPage';

export function GameDetail() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const { games, launchGame, toggleFavorite } = useStore();
  const { success, error: showError } = useToast();
  const [game, setGame] = useState<typeof games[0] | null>(null);
  const [details, setDetails] = useState<GameDetails | null>(null);
  const [settings, setSettings] = useState<GameSettings>({ core: null, fullscreen: null, shader: null });
  const [saving, setSaving] = useState(false);
  const [loading, setLoading] = useState(true);
  const [activeTab, setActiveTab] = useState<'overview' | 'media' | 'settings' | 'achievements'>('overview');

  useEffect(() => {
    if (!id) return;
    
    const fetchDetails = async () => {
      setLoading(true);
      try {
        // First check if game is in local store
        const localGame = games.find(g => g.id === id);
        if (localGame) {
          setGame(localGame);
        }
        
        // Fetch detailed info from backend
        const detailsData = await invoke<GameDetails>('get_game_details', { game_id: id });
        setGame(detailsData.game);
        setDetails(detailsData);
        setSettings(detailsData.settings);
      } catch (e) {
        showError('Erro ao carregar', String(e));
        if (!games.find(g => g.id === id)) {
          navigate('/library');
        }
      } finally {
        setLoading(false);
      }
    };
    
    fetchDetails();
  }, [id]); // eslint-disable-line react-hooks/exhaustive-deps

  if (loading && !game) {
    return (
      <div className="space-y-6 animate-in">
        <div className="flex items-center gap-4">
          <LoadingSkeleton className="w-24 h-24 rounded-xl" />
          <div className="space-y-3">
            <LoadingSkeleton className="h-8 w-64" />
            <LoadingSkeleton className="h-4 w-48" />
          </div>
        </div>
        <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
          {[1,2,3].map(i => <LoadingSkeleton key={i} className="h-32 rounded-xl" />)}
        </div>
      </div>
    );
  }

  if (!game) {
    return (
      <div className="card p-12 text-center">
        <p className="text-arena-textSecondary">Jogo não encontrado</p>
        <button onClick={() => navigate('/library')} className="btn-primary mt-4">Voltar à biblioteca</button>
      </div>
    );
  }

  const platform = getPlatformInfo(game.platform);
  const platformColor = getPlatformColor(game.platform);
  const platformIcon = getPlatformIcon(game.platform);
  const coverUrl = coverOf(game);

  const handleLaunch = async (fullscreen = false) => {
    try {
      await launchGame(game.id, { fullscreen });
    } catch (e) {
      showError('Erro ao iniciar', String(e));
    }
  };

  const handleFavorite = async () => {
    try {
      await toggleFavorite(game.id);
      setGame(prev => prev ? { ...prev, favorite: !prev.favorite } : null);
      success(game.favorite ? 'Removido dos favoritos' : 'Adicionado aos favoritos');
    } catch (e) {
      showError('Erro', String(e));
    }
  };

  const handleSaveSettings = async () => {
    setSaving(true);
    try {
      await invoke('set_game_settings', { game_id: game.id, settings });
      success('Configurações do jogo salvas', 'Valem a partir da próxima vez que ele abrir.');
    } catch (e) {
      showError('Erro ao salvar', String(e));
    } finally {
      setSaving(false);
    }
  };

  const tabs = [
    { id: 'overview', label: 'Visão geral', icon: Gamepad2 },
    { id: 'media', label: 'Mídia', icon: Image },
    { id: 'settings', label: 'Configurações', icon: Settings },
    { id: 'achievements', label: 'BIOS', icon: Shield },
  ];

  return (
    <div className="space-y-6 animate-in">
      {/* Header */}
      <div className="flex flex-col sm:flex-row sm:items-start sm:justify-between gap-4">
        <div className="flex items-start gap-6">
          <button
            onClick={() => navigate('/library')}
            className="btn-secondary p-2 mt-1"
            aria-label="Voltar"
          >
            <ArrowLeft className="w-5 h-5" />
          </button>
          <div className="flex-1">
            <div className="flex items-center gap-2 mb-2">
              <span 
                className="px-2 py-1 rounded text-sm font-medium text-white"
                style={{ backgroundColor: platformColor }}
              >
                {platformIcon} {platform?.short_name || game.platform.toUpperCase()}
              </span>
              {game.favorite && <span className="badge badge-accent"><Star className="w-3 h-3 mr-1" /> Favorito</span>}
              {game.region && <span className="badge badge-info">{game.region}</span>}
            </div>
            <h1 className="text-3xl font-bold text-arena-text mb-1">{game.name}</h1>
            <p className="text-arena-textSecondary">
              {game.developer && <span className="flex items-center gap-1"><User className="w-4 h-4" />{game.developer}</span>}
              {game.publisher && <span className="flex items-center gap-1 ml-4"><Globe className="w-4 h-4" />{game.publisher}</span>}
              {game.release_date && <span className="flex items-center gap-1 ml-4"><Calendar className="w-4 h-4" />{new Date(game.release_date).getFullYear()}</span>}
            </p>
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-3">
          <button
            onClick={handleFavorite}
            className={`btn-secondary gap-2 ${game.favorite ? 'text-red-400' : ''}`}
          >
            {game.favorite ? <Heart className="w-5 h-5 fill-current" /> : <HeartOff className="w-5 h-5" />}
            {game.favorite ? 'Favorito' : 'Favoritar'}
          </button>
          <button onClick={() => handleLaunch(false)} className="btn-primary gap-2">
            <Play className="w-5 h-5" />
            Jogar
          </button>
          <button onClick={() => handleLaunch(true)} className="btn-secondary gap-2">
            <Monitor className="w-5 h-5" />
            Tela cheia
          </button>
        </div>
      </div>

      {/* Hero Cover */}
      <div className="relative h-64 md:h-80 rounded-2xl overflow-hidden bg-arena-bgTerritory">
        {coverUrl ? (
          <img
            src={coverUrl}
            alt={game.name}
            className="w-full h-full object-cover"
          />
        ) : (
          <div className="w-full h-full flex items-center justify-center bg-gradient-to-br from-arena-bgSecondary to-arena-bgTerritory">
            <span className="text-8xl opacity-30">{platformIcon}</span>
          </div>
        )}
        <div className="absolute inset-0 bg-gradient-to-t from-arena-bg/90 via-transparent to-transparent" />
      </div>

      {/* Tabs */}
      <div className="border-b border-arena-border">
        <nav className="flex gap-1 overflow-x-auto pb-1" role="tablist">
          {tabs.map((tab) => (
            <button
              key={tab.id}
              onClick={() => setActiveTab(tab.id as typeof activeTab)}
              className={`flex items-center gap-2 px-4 py-2 rounded-t-lg font-medium transition-colors whitespace-nowrap ${
                activeTab === tab.id
                  ? 'text-arena-accent border-b-2 border-arena-accent'
                  : 'text-arena-textSecondary hover:text-arena-text'
              }`}
              role="tab"
              aria-selected={activeTab === tab.id}
            >
              <tab.icon className="w-4 h-4" />
              {tab.label}
            </button>
          ))}
        </nav>
      </div>

      {/* Tab Content */}
      <div className="space-y-6">
        {activeTab === 'overview' && (
          <div className="grid lg:grid-cols-3 gap-6">
            {/* Main Info */}
            <div className="lg:col-span-2 space-y-6">
              <section className="card p-6">
                <h2 className="text-lg font-semibold text-arena-text mb-4">Descrição</h2>
                <p className="text-arena-textSecondary whitespace-pre-wrap">
                  {game.description || 'Nenhuma descrição disponível.'}
                </p>
              </section>

              <section className="card p-6">
                <h2 className="text-lg font-semibold text-arena-text mb-4">Informações</h2>
                <div className="grid grid-cols-2 gap-4">
                  <InfoRow label="Desenvolvedor" value={game.developer || 'Desconhecido'} Icon={User} />
                  <InfoRow label="Publicadora" value={game.publisher || 'Desconhecido'} Icon={Globe} />
                  <InfoRow label="Lançamento" value={game.release_date ? new Date(game.release_date).toLocaleDateString('pt-BR') : 'Desconhecido'} Icon={Calendar} />
                  <InfoRow label="Gênero" value={game.genre?.join(', ') || 'Não especificado'} Icon={Tag} />
                  <InfoRow label="Jogadores" value={game.players ? `${game.players}` : 'Desconhecido'} Icon={Users} />
                  <InfoRow label="Região" value={game.region || 'Desconhecido'} Icon={Globe} />
                  <InfoRow label="Tamanho" value={game.file_size ? formatBytes(game.file_size) : 'Desconhecido'} Icon={Database} />
                  <InfoRow label="Checksum" value={game.checksum ? game.checksum.substring(0, 16) + '...' : 'N/A'} Icon={Shield} />
                </div>
              </section>

              {game.tags.length > 0 && (
                <section className="card p-6">
                  <h2 className="text-lg font-semibold text-arena-text mb-4">Tags</h2>
                  <div className="flex flex-wrap gap-2">
                    {game.tags.map(tag => (
                      <span key={tag} className="badge badge-info">{tag}</span>
                    ))}
                  </div>
                </section>
              )}
            </div>

            {/* Sidebar */}
            <div className="space-y-6">
              <section className="card p-6">
                <h2 className="text-lg font-semibold text-arena-text mb-4">Estatísticas</h2>
                <div className="space-y-4">
                  <StatRow label="Vezes jogado" value={game.play_count || 0} Icon={Monitor} />
                  <StatRow label="Tempo total" value={formatPlaytime(game.total_playtime)} Icon={Clock} />
                  <StatRow label="Última vez" value={game.last_played ? new Date(game.last_played).toLocaleDateString('pt-BR') : 'Nunca'} Icon={Calendar} />
                  <StatRow label="Avaliação" value={game.rating ? `${game.rating}/10` : 'Não avaliado'} Icon={Star} />
                  <StatRow label="Adicionado em" value={game.created_at ? new Date(game.created_at).toLocaleDateString('pt-BR') : 'Desconhecido'} Icon={Calendar} />
                </div>
              </section>

              <section className="card p-6">
                <h2 className="text-lg font-semibold text-arena-text mb-4">Emulador</h2>
                <div className="space-y-3">
                  <InfoRow label="Emulador" value={game.emulator || 'Padrão da plataforma'} Icon={Cpu} />
                  <InfoRow label="Core" value={game.core || 'Padrão'} Icon={Cpu} />
                  <InfoRow label="Core deste jogo" value={settings.core || 'Padrão do console'} Icon={Cpu} />
                  <InfoRow label="Tela cheia" value={settings.fullscreen === null ? 'Padrão' : settings.fullscreen ? 'Sim' : 'Não'} Icon={Monitor} />
                </div>
              </section>

              <section className="card p-6">
                <h2 className="text-lg font-semibold text-arena-text mb-4">Cores Disponíveis</h2>
                {details?.available_cores.length ? (
                  <div className="space-y-2 max-h-60 overflow-y-auto">
                    {details.available_cores.map((core) => (
                      <div key={core} className="flex items-center justify-between p-2 rounded-lg bg-arena-bgTerritory hover:bg-arena-border/50 transition-colors">
                        <div className="flex items-center gap-2">
                          <span className="w-2 h-2 rounded-full bg-arena-accent" />
                          <span className="text-sm text-arena-text">{core}</span>
                        </div>
                        <span className="badge badge-accent text-xs">Instalado</span>
                      </div>
                    ))}
                  </div>
                ) : (
                  <p className="text-arena-textSecondary text-sm">Nenhum core instalado para este console. Baixe em Configurações, Emuladores.</p>
                )}
              </section>
            </div>
          </div>
        )}

        {activeTab === 'media' && (
          <div className="card p-6">
            <h2 className="text-lg font-semibold text-arena-text mb-4">Capturas de tela</h2>
            {game.screenshots && game.screenshots.length > 0 ? (
              <div className="grid grid-cols-2 md:grid-cols-4 gap-4">
                {game.screenshots.map((screenshot, i) => (
                  <div key={i} className="relative aspect-video rounded-lg overflow-hidden bg-arena-bgTerritory group">
                    <img
                      src={screenshot}
                      alt={`${game.name} screenshot ${i + 1}`}
                      className="w-full h-full object-cover transition-transform duration-300 group-hover:scale-105"
                      loading="lazy"
                    />
                    <div className="absolute inset-0 bg-arena-bg/60 opacity-0 group-hover:opacity-100 transition-opacity flex items-center justify-center">
                      <button className="btn-primary">
                        <ExternalLink className="w-4 h-4" />
                        Ver original
                      </button>
                    </div>
                  </div>
                ))}
              </div>
            ) : (
              <div className="text-center py-12 text-arena-textSecondary">
                <Image className="w-12 h-12 mx-auto mb-4 opacity-50" />
                <p>Nenhuma captura de tela disponível</p>
              </div>
            )}
          </div>
        )}

        {activeTab === 'settings' && (
          <div className="card p-6 space-y-6">
            <h2 className="text-lg font-semibold text-arena-text">Configurações do Jogo</h2>

            <div className="grid md:grid-cols-2 gap-6">
              <div>
                <h3 className="font-medium text-arena-text mb-3">Core</h3>
                <select
                  className="input"
                  value={settings.core ?? ''}
                  onChange={(e) => setSettings({ ...settings, core: e.target.value || null })}
                >
                  <option value="">Padrão do console ({platform?.best_emulator || 'auto'})</option>
                  {details?.available_cores.map((core) => (
                    <option key={core} value={core}>{core}</option>
                  ))}
                </select>
              </div>

              <div>
                <h3 className="font-medium text-arena-text mb-3">Vídeo e Shader</h3>
                <div className="space-y-3">
                  <select
                    className="input"
                    value={settings.fullscreen === null ? '' : String(settings.fullscreen)}
                    onChange={(e) => setSettings({ ...settings, fullscreen: e.target.value === '' ? null : e.target.value === 'true' })}
                  >
                    <option value="">Tela cheia: padrão do console</option>
                    <option value="true">Sempre em tela cheia</option>
                    <option value="false">Sempre em janela</option>
                  </select>
                  <select
                    className="input"
                    value={settings.shader ?? ''}
                    onChange={(e) => setSettings({ ...settings, shader: e.target.value || null })}
                  >
                    <option value="">Shader: automático (pela nota do computador)</option>
                    {details?.shaders.map((s) => (
                      <option key={s.id} value={s.id}>{s.nome}</option>
                    ))}
                  </select>
                </div>
              </div>
            </div>

            <div className="pt-4 border-t border-arena-border">
              <button className="btn-primary" onClick={handleSaveSettings} disabled={saving}>
                {saving ? 'Salvando...' : 'Salvar configurações'}
              </button>
            </div>
          </div>
        )}

        {activeTab === 'achievements' && (
          <div className="card p-6">
            <h2 className="text-lg font-semibold text-arena-text mb-4">BIOS do console</h2>
            {details?.bios.length ? (
              <div className="space-y-2">
                {details.bios.map((b) => (
                  <div key={b.arquivo} className="flex items-center justify-between p-3 rounded-lg bg-arena-bgTerritory">
                    <div>
                      <p className="text-sm text-arena-text">{b.nome}</p>
                      <p className="text-xs text-arena-textMuted font-mono">system/{b.arquivo}</p>
                    </div>
                    <span className={`badge ${b.existe && b.md5_correto !== false ? 'badge-accent' : 'badge-warning'}`}>
                      {!b.existe ? 'Falta' : b.md5_correto === false ? 'Arquivo diferente do esperado' : 'Ok'}
                    </span>
                  </div>
                ))}
                <p className="text-xs text-arena-textMuted pt-2">
                  A BIOS é do console de quem a copiou: o Atlas não baixa nem distribui BIOS.
                </p>
              </div>
            ) : (
              <p className="text-arena-textSecondary">Este console não precisa de BIOS.</p>
            )}
          </div>
        )}
      </div>
    </div>
  );
}

function InfoRow({ label, value, Icon }: { label: string; value: string; Icon: React.ComponentType<{ className?: string }> }) {
  return (
    <div className="flex items-center gap-3 p-3 rounded-lg bg-arena-bgTerritory">
      <Icon className="w-5 h-5 text-arena-textMuted" />
      <div>
        <p className="text-xs text-arena-textMuted">{label}</p>
        <p className="text-sm text-arena-text font-mono truncate">{value}</p>
      </div>
    </div>
  );
}

function StatRow({ label, value, Icon }: { label: string; value: string | number; Icon: React.ComponentType<{ className?: string }> }) {
  return (
    <div className="flex items-center gap-3 p-3 rounded-lg bg-arena-bgTerritory">
      <Icon className="w-5 h-5 text-arena-accent" />
      <div>
        <p className="text-xs text-arena-textMuted">{label}</p>
        <p className="text-sm text-arena-text font-medium">{value}</p>
      </div>
    </div>
  );
}

function formatBytes(bytes: number): string {
  if (bytes === 0) return '0 B';
  const k = 1024;
  const sizes = ['B', 'KB', 'MB', 'GB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return parseFloat((bytes / Math.pow(k, i)).toFixed(1)) + ' ' + sizes[i];
}

function formatPlaytime(seconds: number): string {
  if (seconds < 60) return `${seconds}s`;
  if (seconds < 3600) return `${Math.floor(seconds / 60)}m`;
  if (seconds < 86400) return `${Math.floor(seconds / 3600)}h ${Math.floor((seconds % 3600) / 60)}m`;
  return `${Math.floor(seconds / 86400)}d ${Math.floor((seconds % 86400) / 3600)}h`;
}

