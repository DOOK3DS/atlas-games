import { useEffect, useState } from 'react';
import { 
  Wifi, Users, Plus, Copy, Check, X, 
  Shield, Clock, Settings,
  Gamepad2, Link2,
} from 'lucide-react';
import { Link } from 'react-router-dom';
import { useStore } from '@/stores/useStore';
import type { RelaySession } from '@/types';
import { invoke } from '@tauri-apps/api/core';
import { useToast } from '@/components/ui/Toaster';
import { getPlatformColor, getPlatformIcon } from '@/types';

export function Netplay() {
  const { games, config, loadGames, loadConfig } = useStore();
  const { success, error: showError } = useToast();
  const [activeTab, setActiveTab] = useState<'host' | 'join' | 'sessions'>('host');
  const [hostForm, setHostForm] = useState({ game_id: '', max_players: 2 });
  // Quem entra precisa do mesmo jogo: o Rust abre o jogo já conectado em quem hospeda.
  const [joinForm, setJoinForm] = useState({ session_code: '', game_id: '', player_name: '' });
  const [creating, setCreating] = useState(false);
  const [joining, setJoining] = useState(false);
  const [currentSession, setCurrentSession] = useState<RelaySession | null>(null);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    loadGames({ page_size: 500 });
    loadConfig();
    // A sala continua aberta se a pessoa trocou de página.
    invoke<RelaySession | null>('get_relay_session').then(s => { if (s) setCurrentSession(s); }).catch(() => {});
  }, [loadGames, loadConfig]);

  useEffect(() => {
    if (config && !joinForm.player_name) setJoinForm(f => ({ ...f, player_name: config.network.player_name }));
  }, [config]); // eslint-disable-line react-hooks/exhaustive-deps

  const handleCreateSession = async () => {
    if (!hostForm.game_id) {
      showError('Selecione um jogo');
      return;
    }
    setCreating(true);
    try {
      const session = await invoke<RelaySession>('create_relay_session', { request: hostForm });
      setCurrentSession(session);
      setActiveTab('sessions');
      success('Sessão criada! Código: ' + session.code);
    } catch (e) {
      showError('Erro ao criar sessão', String(e));
    } finally {
      setCreating(false);
    }
  };

  const handleJoinSession = async () => {
    if (!joinForm.session_code || !joinForm.game_id || !joinForm.player_name) {
      showError('Preencha o código, o jogo e o seu nome');
      return;
    }
    setJoining(true);
    try {
      // O nome vale para todas as partidas: fica na configuração (network.player_name).
      if (config && config.network.player_name !== joinForm.player_name) {
        const novo = { ...config, network: { ...config.network, player_name: joinForm.player_name } };
        await invoke('update_settings', { request: { config: novo } });
      }
      const session = await invoke<RelaySession>('join_relay_session', {
        request: { session_code: joinForm.session_code, game_id: joinForm.game_id },
      });
      setCurrentSession(session);
      setActiveTab('sessions');
      success('Entrou na sessão!');
    } catch (e) {
      showError('Erro ao entrar', String(e));
    } finally {
      setJoining(false);
    }
  };

  const handleLeaveSession = async () => {
    try {
      await invoke('leave_relay_session');
      setCurrentSession(null);
      success('Saiu da sessão');
    } catch (e) {
      showError('Erro', String(e));
    }
  };

  const copyCode = async (code: string) => {
    try {
      await invoke('copy_to_clipboard', { text: code });
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
      success('Código copiado!');
    } catch (e) {
      showError('Erro ao copiar', String(e));
    }
  };

  const selectedGame = games.find(g => g.id === hostForm.game_id);
  const sessionGame = currentSession ? games.find(g => g.id === currentSession.game_id) : undefined;
  const platformColor = selectedGame ? getPlatformColor(selectedGame.platform) : '#686880';
  const platformIcon = selectedGame ? getPlatformIcon(selectedGame.platform) : '🎮';

  return (
    <div className="space-y-6 animate-in">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-arena-text flex items-center gap-2">
            <Users className="w-6 h-6 text-arena-accent" />
            Netplay
          </h1>
          <p className="text-arena-textSecondary mt-1">
            Jogue com amigos pelo código da sala: na rede local, sem configurar nada
          </p>
        </div>
        <div className="flex gap-2">
          <Link to="/settings" className="btn-secondary gap-2">
            <Settings className="w-4 h-4" />
            Configurações de rede
          </Link>
        </div>
      </div>

      {/* Tabs */}
      <div className="border-b border-arena-border">
        <nav className="flex gap-1 overflow-x-auto pb-1" role="tablist">
          {[
            { id: 'host', label: 'Hospedar', icon: Wifi },
            { id: 'join', label: 'Entrar', icon: Link2 },
            { id: 'sessions', label: 'Sessões', icon: Users },
          ].map(tab => (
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

      {/* Host Tab */}
      {activeTab === 'host' && (
        <div className="grid lg:grid-cols-2 gap-6">
          <div className="card p-6">
            <h2 className="text-lg font-semibold text-arena-text mb-4">Criar Nova Sessão</h2>
            
            <div className="space-y-4">
              <div>
                <label className="block text-sm font-medium text-arena-textSecondary mb-1">Jogo</label>
                <select
                  value={hostForm.game_id}
                  onChange={(e) => setHostForm({ ...hostForm, game_id: e.target.value })}
                  className="input"
                >
                  <option value="">Selecione um jogo...</option>
                  {games.map(game => (
                    <option key={game.id} value={game.id}>
                      {game.name} ({game.platform.toUpperCase()})
                    </option>
                  ))}
                </select>
              </div>

              <div>
                <label className="block text-sm font-medium text-arena-textSecondary mb-1">Máximo de jogadores</label>
                <select
                  value={hostForm.max_players}
                  onChange={(e) => setHostForm({ ...hostForm, max_players: parseInt(e.target.value) })}
                  className="input max-w-xs"
                >
                  <option value={2}>2 jogadores</option>
                  <option value={3}>3 jogadores</option>
                  <option value={4}>4 jogadores</option>
                  <option value={5}>5 jogadores</option>
                </select>
              </div>

              {selectedGame && (
                <div className="p-4 bg-arena-bgTerritory rounded-lg border border-arena-border">
                  <div className="flex items-center gap-3">
                    <span 
                      className="w-10 h-10 rounded-lg flex items-center justify-center text-xl"
                      style={{ backgroundColor: platformColor + '20' }}
                    >
                      <span style={{ color: platformColor }}>{platformIcon}</span>
                    </span>
                    <div>
                      <h3 className="font-medium text-arena-text">{selectedGame.name}</h3>
                      <p className="text-sm text-arena-textSecondary">{selectedGame.platform.toUpperCase()}</p>
                    </div>
                  </div>
                </div>
              )}

              <button
                onClick={handleCreateSession}
                disabled={creating || !hostForm.game_id}
                className="btn-primary w-full justify-center gap-2"
              >
                <Wifi className="w-4 h-4" />
                {creating ? 'Criando...' : 'Criar sessão'}
              </button>
            </div>
          </div>

          <div className="card p-6">
            <h2 className="text-lg font-semibold text-arena-text mb-4">Como funciona</h2>
            <div className="space-y-4 text-arena-textSecondary">
              <Step number={1} title="Escolha o jogo" desc="Selecione qualquer jogo da sua biblioteca que suporte netplay." />
              <Step number={2} title="Crie a sessão" desc="Na rede local o código tem 7 letras (vem do endereço do computador). Com servidor de partidas, 6." />
              <Step number={3} title="Compartilhe" desc="Passe o código para quem vai jogar com você." />
              <Step number={4} title="Jogue!" desc="Quem entra escolhe o mesmo jogo e digita o código: o RetroArch conecta direto em você." />
            </div>

            <div className="mt-6 p-4 bg-arena-accentDim rounded-lg border border-arena-accent/30">
              <h3 className="font-medium text-arena-accent mb-2 flex items-center gap-2">
                <Shield className="w-4 h-4" />
                Segurança
              </h3>
              <ul className="text-sm text-arena-textSecondary space-y-1">
                <li>• Sem cadastro, sem login, sem telemetria</li>
                <li>• O servidor de partidas só apresenta os dois computadores: o jogo vai direto entre eles</li>
                <li>• A sala some 30 segundos depois que quem hospeda fecha o Atlas</li>
                <li>• O jogo em rede não é criptografado: jogue com quem você conhece</li>
              </ul>
            </div>
          </div>
        </div>
      )}

      {/* Join Tab */}
      {activeTab === 'join' && (
        <div className="max-w-md">
          <div className="card p-6">
            <h2 className="text-lg font-semibold text-arena-text mb-4">Entrar em Sessão</h2>
            
            <div className="space-y-4">
              <div>
                <label className="block text-sm font-medium text-arena-textSecondary mb-1">Código da sessão</label>
                <div className="flex gap-2">
                  <input
                    type="text"
                    value={joinForm.session_code}
                    onChange={(e) => setJoinForm({ ...joinForm, session_code: e.target.value.toUpperCase() })}
                    className="input flex-1 text-center text-lg font-mono tracking-widest"
                    placeholder="ABCD234"
                    maxLength={7}
                    autoFocus
                  />
                </div>
              </div>

              <div>
                <label className="block text-sm font-medium text-arena-textSecondary mb-1">Jogo (o mesmo de quem hospeda)</label>
                <select
                  value={joinForm.game_id}
                  onChange={(e) => setJoinForm({ ...joinForm, game_id: e.target.value })}
                  className="input"
                >
                  <option value="">Selecione um jogo...</option>
                  {games.map(game => (
                    <option key={game.id} value={game.id}>{game.name} ({game.platform.toUpperCase()})</option>
                  ))}
                </select>
              </div>

              <div>
                <label className="block text-sm font-medium text-arena-textSecondary mb-1">Seu nome</label>
                <input
                  type="text"
                  value={joinForm.player_name}
                  onChange={(e) => setJoinForm({ ...joinForm, player_name: e.target.value })}
                  className="input"
                  placeholder="Player1"
                  maxLength={20}
                />
              </div>

              <button
                onClick={handleJoinSession}
                disabled={joining || !joinForm.session_code || !joinForm.game_id || !joinForm.player_name}
                className="btn-primary w-full justify-center gap-2"
              >
                <Link2 className="w-4 h-4" />
                {joining ? 'Entrando...' : 'Entrar na sessão'}
              </button>

              <p className="text-center text-sm text-arena-textSecondary">
                O código deve ser fornecido pelo host da sessão.
              </p>
            </div>
          </div>

          <div className="card p-6 mt-4">
            <h3 className="font-medium text-arena-text mb-3">Dicas</h3>
            <ul className="text-sm text-arena-textSecondary space-y-2">
              <li className="flex items-center gap-2"><Gamepad2 className="w-4 h-4" /> Certifique-se de ter o mesmo jogo (mesma região/versão)</li>
              <li className="flex items-center gap-2"><Wifi className="w-4 h-4" /> Conexão estável recomendada (cabo ou WiFi 5GHz)</li>
              <li className="flex items-center gap-2"><Shield className="w-4 h-4" /> Firewall/antivírus podem bloquear — adicione exceção se necessário</li>
              <li className="flex items-center gap-2"><Clock className="w-4 h-4" /> A sala fecha quando quem hospeda sai</li>
            </ul>
          </div>
        </div>
      )}

      {/* Sessions Tab */}
      {activeTab === 'sessions' && (
        <div className="space-y-6">
          {currentSession ? (
            <div className="card p-6">
              <div className="flex items-start justify-between mb-6">
                <div>
                  <h2 className="text-lg font-semibold text-arena-text">Sessão Ativa</h2>
                  <p className="text-arena-textSecondary text-sm">{currentSession.relay_url ? 'Pelo servidor de partidas' : 'Na rede local'}</p>
                </div>
                <div className="flex items-center gap-3">
                  <div className="flex items-center gap-2 px-3 py-1 rounded-full bg-green-500/20 text-green-400 text-sm font-medium">
                    <span className="w-2 h-2 rounded-full bg-green-500 animate-pulse" />
                    Online
                  </div>
                  <button onClick={handleLeaveSession} className="btn-danger gap-2">
                    <X className="w-4 h-4" />
                    Sair
                  </button>
                </div>
              </div>

              <div className="grid md:grid-cols-3 gap-4 mb-6">
                <SessionInfo label="Código" value={currentSession.code} icon={Shield} copyable onCopy={() => copyCode(currentSession.code)} copied={copied} />
                <SessionInfo label="Jogo" value={sessionGame?.name ?? currentSession.game_id} icon={Gamepad2} />
                <SessionInfo label="Jogadores" value={`${currentSession.players?.length || 0}/${currentSession.max_players}`} icon={Users} />
              </div>

              <div>
                <h3 className="font-medium text-arena-text mb-3">Jogadores Conectados</h3>
                <div className="space-y-2">
                  {currentSession.players?.map((player) => (
                    <div key={player.id} className="flex items-center justify-between p-3 bg-arena-bgTerritory rounded-lg border border-arena-border">
                      <div className="flex items-center gap-3">
                        <div className="w-8 h-8 rounded-full bg-arena-accentDim flex items-center justify-center">
                          <span className="text-arena-accent font-medium">{(player.name[0] || '?').toUpperCase()}</span>
                        </div>
                        <div>
                          <p className="font-medium text-arena-text">{player.name} {player.is_host && <span className="badge badge-accent ml-2 text-xs">Host</span>}</p>
                          <p className="text-xs text-arena-textMuted">{player.connected ? 'Conectado' : 'Desconectado'}</p>
                        </div>
                      </div>
                      <div className="text-right">
                        <p className="text-sm font-mono text-arena-text">{player.latency_ms}ms</p>
                        <p className="text-xs text-arena-textMuted">Latência</p>
                      </div>
                    </div>
                  ))}
                  {(!currentSession.players || currentSession.players.length === 0) && (
                    <p className="text-arena-textMuted text-center py-4">Aguardando jogadores...</p>
                  )}
                </div>
              </div>
            </div>
          ) : (
            <div className="card p-12 text-center">
              <Wifi className="w-16 h-16 text-arena-textMuted mx-auto mb-4" />
              <h3 className="text-xl font-medium text-arena-text mb-2">Nenhuma sessão ativa</h3>
              <p className="text-arena-textSecondary mb-6 max-w-md mx-auto">
                Crie uma nova sessão na aba "Hospedar" ou entre em uma existente na aba "Entrar".
              </p>
              <div className="flex justify-center gap-3">
                <button onClick={() => setActiveTab('host')} className="btn-primary gap-2">
                  <Plus className="w-4 h-4" />
                  Criar sessão
                </button>
                <button onClick={() => setActiveTab('join')} className="btn-secondary gap-2">
                  <Link2 className="w-4 h-4" />
                  Entrar na sessão
                </button>
              </div>
            </div>
          )}

          {/* Recent Sessions History */}
          <div className="card p-6">
            <h3 className="font-semibold text-arena-text mb-4 flex items-center gap-2">
              <Clock className="w-5 h-5" />
              Histórico Recente
            </h3>
            <p className="text-arena-textSecondary text-sm">Em desenvolvimento — sessões anteriores aparecerão aqui</p>
          </div>
        </div>
      )}
    </div>
  );
}

function Step({ number, title, desc }: { number: number; title: string; desc: string }) {
  return (
    <div className="flex items-start gap-3">
      <div className="flex-shrink-0 w-8 h-8 rounded-full bg-arena-accentDim text-arena-accent flex items-center justify-center font-bold text-sm">
        {number}
      </div>
      <div>
        <h4 className="font-medium text-arena-text">{title}</h4>
        <p className="text-sm text-arena-textSecondary">{desc}</p>
      </div>
    </div>
  );
}

function SessionInfo({ label, value, icon: Icon, copyable, onCopy, copied }: { 
  label: string; 
  value: string; 
  icon: React.ComponentType<{ className?: string }>;
  copyable?: boolean;
  onCopy?: () => void;
  copied?: boolean;
}) {
  return (
    <div className="p-4 bg-arena-bgTerritory rounded-lg border border-arena-border">
      <p className="text-xs text-arena-textMuted uppercase tracking-wide mb-1">{label}</p>
      <div className="flex items-center gap-2">
        <Icon className="w-5 h-5 text-arena-accent" />
        <span className="font-mono text-arena-text break-all">{value}</span>
        {copyable && (
          <button
            onClick={onCopy}
            className="ml-auto p-1.5 rounded-lg text-arena-textMuted hover:text-arena-accent hover:bg-arena-bg transition-colors"
            aria-label={copied ? 'Copiado!' : 'Copiar código'}
          >
            {copied ? <Check className="w-4 h-4" /> : <Copy className="w-4 h-4" />}
          </button>
        )}
      </div>
    </div>
  );
}