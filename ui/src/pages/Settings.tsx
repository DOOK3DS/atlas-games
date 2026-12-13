import { useEffect, useState } from 'react';
import { 
  FolderPlus, Trash2, Save, RefreshCw, Download, 
  Monitor, Cpu, Shield,
  Palette,
  Gamepad2, Users, Cog, Database,
} from 'lucide-react';
import { useStore } from '@/stores/useStore';
import { invoke } from '@tauri-apps/api/core';
import { useToast } from '@/components/ui/Toaster';
import { PLATFORMS } from '@/types';
import type { ConsoleInfo, ShaderInfo } from '@/types';

// Os mesmos filtros do Rust (crates/arena-emulator/src/graphics.rs).
const SHADERS: ShaderInfo[] = [
  { id: 'none', nome: 'Nenhum' },
  { id: 'pixel-perfect', nome: 'Pixel Perfect (escala inteira)' },
  { id: 'fsr', nome: 'FSR' },
  { id: 'catmull-rom', nome: 'Catmull-Rom' },
  { id: 'crt-leve', nome: 'CRT leve' },
  { id: 'crt-geom', nome: 'CRT Geom' },
  { id: 'crt-royale', nome: 'CRT Royale (pesado)' },
];

export function Settings() {
  const { config, hardware, loadConfig } = useStore();
  const { success, error: showError } = useToast();
  const [localConfig, setLocalConfig] = useState<typeof config | null>(null);
  const [saving, setSaving] = useState(false);
  const [activeSection, setActiveSection] = useState<string>('library');
  const [scanning, setScanning] = useState(false);
  const [testingNetplay, setTestingNetplay] = useState(false);
  const [netResult, setNetResult] = useState<string | null>(null);
  const [consoles, setConsoles] = useState<ConsoleInfo[]>([]);
  const [installedCores, setInstalledCores] = useState<string[]>([]);
  const [arenaInUse, setArenaInUse] = useState(false);

  useEffect(() => {
    if (config) setLocalConfig({ ...config });
  }, [config]);

  useEffect(() => {
    loadConfig();
    // Os cores de verdade de cada console vêm do catálogo do Rust (a 0.1 mostrava nomes que não existem no libretro).
    invoke<ConsoleInfo[]>('get_consoles').then(setConsoles).catch(() => {});
    invoke<string[]>('get_available_cores').then(setInstalledCores).catch(() => {});
    invoke<{ arena: { em_uso: boolean } }>('get_settings').then(r => setArenaInUse(r.arena?.em_uso ?? false)).catch(() => {});
  }, [loadConfig]);

  const sections = [
    { id: 'library', label: 'Biblioteca', icon: Gamepad2, desc: 'Pastas de jogos, escaneamento e organização' },
    { id: 'emulators', label: 'Emuladores', icon: Cpu, desc: 'Cores, emuladores e configurações por plataforma' },
    { id: 'video', label: 'Vídeo & Shaders', icon: Monitor, desc: 'Resolução, shaders, upscaling e perfis de hardware' },
    { id: 'network', label: 'Netplay', icon: Users, desc: 'Seu nome, servidor de partidas e STUN' },
    { id: 'ui', label: 'Interface', icon: Palette, desc: 'Tema, idioma, comportamento da janela' },
    { id: 'advanced', label: 'Avançado', icon: Cog, desc: 'Logs, cache, backup e restaurar' },
  ];

  const handleSave = async () => {
    if (!localConfig) return;
    setSaving(true);
    try {
      await invoke('update_settings', { request: { config: localConfig } });
      success('Configurações salvas');
      loadConfig();
    } catch (e) {
      showError('Erro ao salvar', String(e));
    } finally {
      setSaving(false);
    }
  };

  const handleAddLibraryPath = async () => {
    try {
      const paths = await invoke<string[]>('pick_folder', { 
        request: { title: 'Selecionar pasta de jogos', multiple: true } 
      });
      if (paths.length === 0) return;
      if (localConfig) {
        const newPaths = [...new Set([...localConfig.games.library_paths, ...paths])];
        setLocalConfig({ ...localConfig, games: { ...localConfig.games, library_paths: newPaths } });
      }
      success(`${paths.length} pasta(s) adicionada(s)`);
    } catch (e) {
      showError('Erro ao adicionar pasta', String(e));
    }
  };

  const handleRemoveLibraryPath = (path: string) => {
    if (localConfig) {
      setLocalConfig({
        ...localConfig,
        games: { ...localConfig.games, library_paths: localConfig.games.library_paths.filter(p => p !== path) }
      });
    }
  };

  const handleScanLibrary = async () => {
    setScanning(true);
    try {
      const found = await invoke<number>('scan_games', { request: { paths: localConfig?.games.library_paths || [] } });
      success('Biblioteca escaneada', `${found} jogo(s) encontrado(s).`);
      loadConfig();
    } catch (e) {
      showError('Erro ao escanear', String(e));
    } finally {
      setScanning(false);
    }
  };

  const handleTestNetplay = async () => {
    setTestingNetplay(true);
    try {
      const r = await invoke<{ nat: string; public_address: string | null; lan_code: string | null }>('test_network');
      const texto = `Rede: ${r.nat}. Endereço na internet: ${r.public_address ?? 'não descoberto'}. Código na rede local: ${r.lan_code ?? 'sem rede local'}.`;
      setNetResult(texto);
      success('Teste de conectividade concluído', texto);
    } catch (e) {
      showError('Falha no teste', String(e));
    } finally {
      setTestingNetplay(false);
    }
  };

  const runAction = async (command: string, title: string, reload = false) => {
    try {
      const where = await invoke<string>(command);
      success(title, `Cópia em ${where}`);
      if (reload) loadConfig();
    } catch (e) {
      showError('Erro', String(e));
    }
  };

  if (!localConfig) {
    return (
      <div className="flex items-center justify-center h-[60vh]">
        <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-arena-accent" />
      </div>
    );
  }

  return (
    <div className="flex h-full">
      {/* Sidebar */}
      <aside className="w-56 bg-arena-bgSecondary border-r border-arena-border flex flex-col">
        <div className="p-4 border-b border-arena-border">
          <h2 className="font-semibold text-arena-text">Configurações</h2>
        </div>
        <nav className="flex-1 py-4 px-2 overflow-y-auto">
          <ul className="space-y-1" role="list">
            {sections.map(section => (
              <li key={section.id}>
                <button
                  onClick={() => setActiveSection(section.id)}
                  className={`w-full flex items-center gap-3 px-3 py-2.5 rounded-lg transition-colors ${
                    activeSection === section.id
                      ? 'bg-arena-accentDim text-arena-accent'
                      : 'text-arena-textSecondary hover:text-arena-text hover:bg-arena-bgTerritory'
                  }`}
                  aria-current={activeSection === section.id ? 'page' : undefined}
                >
                  <section.icon className="w-5 h-5 flex-shrink-0" />
                  <span className="font-medium">{section.label}</span>
                </button>
              </li>
            ))}
          </ul>
        </nav>
        <div className="p-4 border-t border-arena-border">
          <button onClick={handleSave} disabled={saving} className="btn-primary w-full justify-center gap-2">
            <Save className="w-4 h-4" />
            {saving ? 'Salvando...' : 'Salvar alterações'}
          </button>
        </div>
      </aside>

      {/* Content */}
      <main className="flex-1 overflow-y-auto p-6 lg:p-8">
        {sections.map(section => (
          <section key={section.id} className={activeSection === section.id ? 'block' : 'hidden'}>
            <div className="mb-8">
              <h1 className="text-2xl font-bold text-arena-text flex items-center gap-2">
                <section.icon className="w-6 h-6 text-arena-accent" />
                {section.label}
              </h1>
              <p className="text-arena-textSecondary mt-1">{section.desc}</p>
            </div>

            {activeSection === 'library' && (
              <div className="space-y-6">
                <div className="card p-6">
                  <h2 className="text-lg font-semibold text-arena-text mb-4 flex items-center gap-2">
                    <FolderPlus className="w-5 h-5" />
                    Pastas da Biblioteca
                  </h2>
                  <p className="text-arena-textSecondary text-sm mb-4">
                    Adicione pastas onde seus jogos estão localizados. O Arena fará o escaneamento automático.
                  </p>
                  <div className="space-y-2 mb-4">
                    {localConfig.games.library_paths.length > 0 ? (
                      localConfig.games.library_paths.map((path, i) => (
                        <div key={i} className="flex items-center justify-between p-3 bg-arena-bgTerritory rounded-lg border border-arena-border">
                          <span className="text-sm text-arena-text font-mono truncate flex-1">{path}</span>
                          <button
                            onClick={() => handleRemoveLibraryPath(path)}
                            className="p-2 text-arena-textMuted hover:text-arena-danger hover:bg-arena-danger/10 rounded-lg transition-colors"
                            aria-label="Remover pasta"
                          >
                            <Trash2 className="w-4 h-4" />
                          </button>
                        </div>
                      ))
                    ) : (
                      <p className="text-arena-textMuted text-center py-8">Nenhuma pasta configurada</p>
                    )}
                  </div>
                  <div className="flex gap-2">
                    <button onClick={handleAddLibraryPath} className="btn-secondary gap-2">
                      <FolderPlus className="w-4 h-4" />
                      Adicionar pasta
                    </button>
                    <button onClick={handleScanLibrary} disabled={scanning} className="btn-secondary gap-2">
                      <RefreshCw className={`w-4 h-4 ${scanning ? 'animate-spin' : ''}`} />
                      {scanning ? 'Escaneando...' : 'Escanear agora'}
                    </button>
                  </div>
                </div>

                <div className="card p-6">
                  <h2 className="text-lg font-semibold text-arena-text mb-4">Opções de Escaneamento</h2>
                  <div className="grid md:grid-cols-2 gap-4">
                    <label className="flex items-center gap-3 cursor-pointer">
                      <input
                        type="checkbox"
                        checked={localConfig.games.auto_scan}
                        onChange={(e) => setLocalConfig({ ...localConfig!, games: { ...localConfig!.games, auto_scan: e.target.checked } })}
                        className="w-4 h-4 rounded border-arena-border bg-arena-bgSecondary text-arena-accent focus:ring-arena-accent"
                      />
                      <span className="text-arena-text">Escanear automaticamente na inicialização</span>
                    </label>
                    <label className="flex items-center gap-3 cursor-pointer">
                      <input
                        type="checkbox"
                        checked={localConfig.games.show_hidden}
                        onChange={(e) => setLocalConfig({ ...localConfig!, games: { ...localConfig!.games, show_hidden: e.target.checked } })}
                        className="w-4 h-4 rounded border-arena-border bg-arena-bgSecondary text-arena-accent focus:ring-arena-accent"
                      />
                      <span className="text-arena-text">Mostrar jogos escondidos</span>
                    </label>
                    <label className="flex items-center gap-3 cursor-pointer md:col-span-2">
                      <input
                        type="checkbox"
                        checked={localConfig.games.use_arena}
                        onChange={(e) => setLocalConfig({ ...localConfig!, games: { ...localConfig!.games, use_arena: e.target.checked } })}
                        className="w-4 h-4 rounded border-arena-border bg-arena-bgSecondary text-arena-accent focus:ring-arena-accent"
                      />
                      <span className="text-arena-text">
                        Com o ARENA aberto neste computador, usar a biblioteca e o Jogar do ARENA
                        <span className="block text-sm text-arena-textMuted">
                          {arenaInUse ? 'O ARENA está aberto: a biblioteca abaixo é a dele.' : 'O ARENA não está aberto agora: o Atlas usa as pastas acima.'}
                        </span>
                      </span>
                    </label>
                  </div>
                </div>
              </div>
            )}

            {activeSection === 'emulators' && (
              <div className="space-y-6">
                <div className="card p-6">
                  <h2 className="text-lg font-semibold text-arena-text mb-4">Emulador Padrão</h2>
                  <select
                    value={localConfig.emulator.default_emulator}
                    onChange={(e) => setLocalConfig({ ...localConfig!, emulator: { ...localConfig!.emulator, default_emulator: e.target.value } })}
                    className="input max-w-md"
                  >
                    <option value="retroarch">RetroArch (Recomendado)</option>
                    <option value="standalone">Emuladores Standalone</option>
                  </select>
                </div>

                <div className="card p-6">
                  <h2 className="text-lg font-semibold text-arena-text mb-4">Diretórios</h2>
                  <div className="grid md:grid-cols-2 gap-4">
                    <div>
                      <label className="block text-sm font-medium text-arena-textSecondary mb-1">Diretório de Cores</label>
                      <div className="flex gap-2">
                        <input
                          type="text"
                          value={localConfig.emulator.cores_directory}
                          onChange={(e) => setLocalConfig({ ...localConfig!, emulator: { ...localConfig!.emulator, cores_directory: e.target.value } })}
                          className="input flex-1"
                        />
                        <button className="btn-secondary" onClick={async () => {
                          const paths = await invoke<string[]>('pick_folder', { request: { title: 'Selecionar pasta de cores', multiple: false } });
                          if (paths[0]) setLocalConfig({ ...localConfig!, emulator: { ...localConfig!.emulator, cores_directory: paths[0] } });
                        }}>
                          <FolderPlus className="w-4 h-4" />
                        </button>
                      </div>
                    </div>
                    <div>
                      <label className="block text-sm font-medium text-arena-textSecondary mb-1">Diretório de Assets</label>
                      <div className="flex gap-2">
                        <input
                          type="text"
                          value={localConfig.emulator.assets_directory}
                          onChange={(e) => setLocalConfig({ ...localConfig!, emulator: { ...localConfig!.emulator, assets_directory: e.target.value } })}
                          className="input flex-1"
                        />
                        <button className="btn-secondary" onClick={async () => {
                          const paths = await invoke<string[]>('pick_folder', { request: { title: 'Selecionar pasta de assets', multiple: false } });
                          if (paths[0]) setLocalConfig({ ...localConfig!, emulator: { ...localConfig!.emulator, assets_directory: paths[0] } });
                        }}>
                          <FolderPlus className="w-4 h-4" />
                        </button>
                      </div>
                    </div>
                  </div>
                </div>

                <div className="card p-6">
                  <h2 className="text-lg font-semibold text-arena-text mb-4">Configuração por Plataforma</h2>
                  <div className="overflow-x-auto">
                    <table className="w-full text-sm">
                      <thead>
                        <tr className="text-left text-arena-textMuted border-b border-arena-border">
                          <th className="pb-2 pr-4">Plataforma</th>
                          <th className="pb-2 pr-4">Emulador</th>
                          <th className="pb-2 pr-4">Core</th>
                          <th className="pb-2 pr-4">Fullscreen</th>
                          <th className="pb-2">Ações</th>
                        </tr>
                      </thead>
                      <tbody>
                        {PLATFORMS.map(platform => {
                          const platformConfig = localConfig.emulator.platforms[platform.id] || { emulator: 'auto', core: '', fullscreen: true };
                          const catalog = consoles.find(c => c.id === platform.id);
                          const cores = catalog?.nucleos ?? [];
                          return (
                            <tr key={platform.id} className="border-b border-arena-border/50 hover:bg-arena-bgTerritory/50">
                              <td className="py-3 pr-4 flex items-center gap-2">
                                <span style={{ color: platform.color }}>{platform.icon}</span>
                                <span className="font-medium">{platform.short_name}</span>
                                <span className="text-arena-textMuted text-xs">({platform.name})</span>
                              </td>
                              <td className="py-3 pr-4">
                                <select
                                  value={platformConfig.emulator || 'auto'}
                                  onChange={(e) => {
                                    const newPlatforms = { ...localConfig.emulator.platforms };
                                    newPlatforms[platform.id] = { ...platformConfig, emulator: e.target.value };
                                    setLocalConfig({ ...localConfig!, emulator: { ...localConfig!.emulator, platforms: newPlatforms } });
                                  }}
                                  className="input text-sm py-1"
                                >
                                  <option value="auto">Auto</option>
                                  <option value="retroarch">RetroArch</option>
                                  <option value="standalone">Standalone</option>
                                </select>
                              </td>
                              <td className="py-3 pr-4">
                                <select
                                  value={platformConfig.core || 'auto'}
                                  onChange={(e) => {
                                    const newPlatforms = { ...localConfig.emulator.platforms };
                                    newPlatforms[platform.id] = { ...platformConfig, core: e.target.value };
                                    setLocalConfig({ ...localConfig!, emulator: { ...localConfig!.emulator, platforms: newPlatforms } });
                                  }}
                                  className="input text-sm py-1"
                                >
                                  <option value="auto">Auto</option>
                                  {cores.map(core => (
                                    <option key={core} value={core}>{core}{installedCores.includes(core) ? ' ✓' : ''}</option>
                                  ))}
                                </select>
                              </td>
                              <td className="py-3 pr-4">
                                <label className="flex items-center gap-2 cursor-pointer">
                                  <input
                                    type="checkbox"
                                    checked={platformConfig.fullscreen ?? true}
                                    onChange={(e) => {
                                      const newPlatforms = { ...localConfig.emulator.platforms };
                                      newPlatforms[platform.id] = { ...platformConfig, fullscreen: e.target.checked };
                                      setLocalConfig({ ...localConfig!, emulator: { ...localConfig!.emulator, platforms: newPlatforms } });
                                    }}
                                    className="w-4 h-4 rounded border-arena-border bg-arena-bgSecondary text-arena-accent"
                                  />
                                </label>
                              </td>
                              <td className="py-3">
                                <button className="btn-secondary text-sm gap-1" disabled={cores.length === 0} title={cores.length === 0 ? 'Este console abre por um emulador de fora do RetroArch' : undefined} onClick={async () => {
                                  try {
                                    const core = await invoke<string>('download_core', { platform: platform.id });
                                    success(`Core ${core} baixado para ${platform.short_name}`);
                                    setInstalledCores(await invoke<string[]>('get_available_cores'));
                                  } catch (e) {
                                    showError('Erro ao baixar', String(e));
                                  }
                                }}>
                                  <Download className="w-3 h-3" />
                                  Baixar core
                                </button>
                              </td>
                            </tr>
                          );
                        })}
                      </tbody>
                    </table>
                  </div>
                </div>
              </div>
            )}

            {activeSection === 'video' && (
              <div className="space-y-6">
                <div className="card p-6">
                  <h2 className="text-lg font-semibold text-arena-text mb-4">Perfil de Hardware</h2>
                  <div className="grid md:grid-cols-3 gap-4">
                    <div>
                      <label className="block text-sm font-medium text-arena-textSecondary mb-1">GPU Detectada</label>
                      <p className="text-arena-text font-mono">{hardware?.gpu_name || 'Detectando...'}</p>
                    </div>
                    <div>
                      <label className="block text-sm font-medium text-arena-textSecondary mb-1">Score de Hardware</label>
                      <p className="text-arena-text font-mono">{hardware?.hardware_score || '?'}/5</p>
                    </div>
                    <div>
                      <label className="block text-sm font-medium text-arena-textSecondary mb-1">Forçar Tier</label>
                      <select
                        value={localConfig.hardware.force_gpu_tier || 'auto'}
                        onChange={(e) => setLocalConfig({ ...localConfig!, hardware: { ...localConfig!.hardware, force_gpu_tier: e.target.value === 'auto' ? null : parseInt(e.target.value) } })}
                        className="input"
                      >
                        <option value="auto">Automático</option>
                        <option value="1">Tier 1 (Baixo)</option>
                        <option value="2">Tier 2</option>
                        <option value="3">Tier 3 (Médio)</option>
                        <option value="4">Tier 4</option>
                        <option value="5">Tier 5 (Alto)</option>
                      </select>
                    </div>
                  </div>
                </div>

                <div className="card p-6">
                  <h2 className="text-lg font-semibold text-arena-text mb-4">Shaders e Upscaling</h2>
                  <div className="grid md:grid-cols-2 gap-4">
                    <label className="flex items-center gap-3 cursor-pointer">
                      <input
                        type="checkbox"
                        checked={localConfig.hardware.auto_detect}
                        onChange={(e) => setLocalConfig({ ...localConfig!, hardware: { ...localConfig!.hardware, auto_detect: e.target.checked } })}
                        className="w-4 h-4 rounded border-arena-border bg-arena-bgSecondary text-arena-accent focus:ring-arena-accent"
                      />
                      <span className="text-arena-text">Detecção automática de hardware</span>
                    </label>
                  </div>
                  <div className="mt-4 max-w-md">
                    <label className="block text-sm font-medium text-arena-textSecondary mb-1">Shader de todos os jogos</label>
                    <select
                      className="input"
                      value={localConfig.hardware.shader}
                      onChange={(e) => setLocalConfig({ ...localConfig!, hardware: { ...localConfig!.hardware, shader: e.target.value } })}
                    >
                      <option value="auto">Automático (pela nota do computador)</option>
                      {SHADERS.map(s => <option key={s.id} value={s.id}>{s.nome}</option>)}
                    </select>
                    <p className="text-arena-textMuted text-sm mt-2">Cada jogo pode ter o seu, na aba Configurações da página do jogo.</p>
                  </div>
                </div>
              </div>
            )}

            {activeSection === 'network' && (
              <div className="space-y-6">
                <div className="card p-6">
                  <h2 className="text-lg font-semibold text-arena-text mb-4">Partidas</h2>
                  <div className="grid md:grid-cols-2 gap-4">
                    <div>
                      <label className="block text-sm font-medium text-arena-textSecondary mb-1">Seu nome nas partidas</label>
                      <input
                        type="text"
                        value={localConfig.network.player_name}
                        maxLength={20}
                        onChange={(e) => setLocalConfig({ ...localConfig!, network: { ...localConfig!.network, player_name: e.target.value } })}
                        className="input"
                      />
                    </div>
                    <div>
                      <label className="block text-sm font-medium text-arena-textSecondary mb-1">Servidor de partidas (vazio: só rede local)</label>
                      <input
                        type="text"
                        value={localConfig.network.relay_url}
                        onChange={(e) => setLocalConfig({ ...localConfig!, network: { ...localConfig!.network, relay_url: e.target.value } })}
                        className="input font-mono"
                        placeholder="192.168.0.10:3478"
                      />
                      <p className="text-arena-textMuted text-xs mt-1">Um computador da turma roda <code>atlas relay</code> e os outros põem o endereço dele aqui.</p>
                    </div>
                    <div>
                      <label className="block text-sm font-medium text-arena-textSecondary mb-1">Servidores STUN</label>
                      <textarea
                        value={localConfig.network.stun_servers.join('\n')}
                        onChange={(e) => setLocalConfig({ ...localConfig!, network: { ...localConfig!.network, stun_servers: e.target.value.split('\n').filter(s => s.trim()) } })}
                        className="input min-h-[80px] font-mono text-sm"
                        placeholder="stun.l.google.com:19302&#10;stun1.l.google.com:19302"
                      />
                    </div>
                  </div>
                </div>

                <div className="card p-6">
                  <h2 className="text-lg font-semibold text-arena-text mb-4">Teste de Conectividade</h2>
                  <button onClick={handleTestNetplay} disabled={testingNetplay} className="btn-secondary gap-2">
                    <RefreshCw className={`w-4 h-4 ${testingNetplay ? 'animate-spin' : ''}`} />
                    {testingNetplay ? 'Testando...' : 'Testar conexão Relay/STUN'}
                  </button>
                  <p className="text-arena-textMuted text-sm mt-2">
                    Pergunta aos servidores STUN como este computador aparece na internet e mostra o código da rede local.
                  </p>
                  {netResult && <p className="text-arena-text text-sm mt-3 font-mono">{netResult}</p>}
                </div>
              </div>
            )}

            {activeSection === 'ui' && (
              <div className="space-y-6">
                <div className="card p-6">
                  <h2 className="text-lg font-semibold text-arena-text mb-2">Tema e Idioma</h2>
                  <p className="text-arena-textSecondary text-sm">
                    Tema escuro, em português. O tema claro e outros idiomas ficam para uma próxima versão
                    (na 0.1 as opções existiam, mas não mudavam nada).
                  </p>
                </div>

                <div className="card p-6">
                  <h2 className="text-lg font-semibold text-arena-text mb-4">Comportamento da Janela</h2>
                  <div className="grid md:grid-cols-2 gap-4">
                    <label className="flex items-center gap-3 cursor-pointer">
                      <input
                        type="checkbox"
                        checked={localConfig.ui.minimize_on_launch}
                        onChange={(e) => setLocalConfig({ ...localConfig!, ui: { ...localConfig!.ui, minimize_on_launch: e.target.checked } })}
                        className="w-4 h-4 rounded border-arena-border bg-arena-bgSecondary text-arena-accent focus:ring-arena-accent"
                      />
                      <span className="text-arena-text">Minimizar ao iniciar jogo</span>
                    </label>
                    <label className="flex items-center gap-3 cursor-pointer">
                      <input
                        type="checkbox"
                        checked={localConfig.ui.start_fullscreen}
                        onChange={(e) => setLocalConfig({ ...localConfig!, ui: { ...localConfig!.ui, start_fullscreen: e.target.checked } })}
                        className="w-4 h-4 rounded border-arena-border bg-arena-bgSecondary text-arena-accent focus:ring-arena-accent"
                      />
                      <span className="text-arena-text">Iniciar em tela cheia</span>
                    </label>
                    <label className="flex items-center gap-3 cursor-pointer">
                      <input
                        type="checkbox"
                        checked={localConfig.ui.grid_view}
                        onChange={(e) => setLocalConfig({ ...localConfig!, ui: { ...localConfig!.ui, grid_view: e.target.checked } })}
                        className="w-4 h-4 rounded border-arena-border bg-arena-bgSecondary text-arena-accent focus:ring-arena-accent"
                      />
                      <span className="text-arena-text">Visualização em grade por padrão</span>
                    </label>
                    <label className="flex items-center gap-3 cursor-pointer">
                      <input
                        type="checkbox"
                        checked={localConfig.ui.show_fps}
                        onChange={(e) => setLocalConfig({ ...localConfig!, ui: { ...localConfig!.ui, show_fps: e.target.checked } })}
                        className="w-4 h-4 rounded border-arena-border bg-arena-bgSecondary text-arena-accent focus:ring-arena-accent"
                      />
                      <span className="text-arena-text">Mostrar FPS no jogo</span>
                    </label>
                  </div>
                </div>
              </div>
            )}

            {activeSection === 'advanced' && (
              <div className="space-y-6">
                <div className="card p-6">
                  <h2 className="text-lg font-semibold text-arena-text mb-4">Servidor HTTP Local</h2>
                  <div className="grid md:grid-cols-3 gap-4">
                    <label className="flex items-center gap-3 cursor-pointer">
                      <input
                        type="checkbox"
                        checked={localConfig.web.enable_http_server}
                        onChange={(e) => setLocalConfig({ ...localConfig!, web: { ...localConfig!.web, enable_http_server: e.target.checked } })}
                        className="w-4 h-4 rounded border-arena-border bg-arena-bgSecondary text-arena-accent focus:ring-arena-accent"
                      />
                      <span className="text-arena-text">Habilitar servidor HTTP (porta {localConfig.web.port})</span>
                    </label>
                    <div>
                      <label className="block text-sm font-medium text-arena-textSecondary mb-1">Porta</label>
                      <input
                        type="number"
                        value={localConfig.web.port}
                        onChange={(e) => setLocalConfig({ ...localConfig!, web: { ...localConfig!.web, port: parseInt(e.target.value) || 8778 } })}
                        className="input"
                        min="1024"
                        max="65535"
                      />
                    </div>
                  </div>
                  <p className="text-arena-textMuted text-sm mt-2">
                    Só este computador abre: http://127.0.0.1:{localConfig.web.port} (nunca a rede, para ninguém de fora mexer na sua biblioteca). Muda ao reabrir o Atlas.
                  </p>
                </div>

                <div className="card p-6">
                  <h2 className="text-lg font-semibold text-arena-text mb-4">Dados</h2>
                  <div className="flex flex-wrap gap-2">
                    <button className="btn-secondary gap-2" onClick={() => runAction('backup_data', 'Cópia feita')}>
                      <Download className="w-4 h-4" />
                      Backup configuração
                    </button>
                    <button className="btn-secondary gap-2" onClick={handleScanLibrary} disabled={scanning}>
                      <RefreshCw className="w-4 h-4" />
                      Reindexar biblioteca
                    </button>
                  </div>
                </div>

                <div className="card p-6 border-arena-danger/50">
                  <h2 className="text-lg font-semibold text-arena-text mb-4 flex items-center gap-2">
                    <Shield className="w-5 h-5 text-arena-danger" />
                    Zona de Perigo
                  </h2>
                  <div className="flex flex-wrap gap-2">
                    <button className="btn-danger gap-2" onClick={() => confirm('Voltar todas as configurações ao padrão? Uma cópia é feita antes.') && runAction('reset_settings', 'Configurações de fábrica', true)}>
                      <Trash2 className="w-4 h-4" />
                      Resetar configurações
                    </button>
                    <button className="btn-danger gap-2" onClick={() => confirm('Apagar favoritos, histórico e perfis dos jogos? Uma cópia é feita antes; os jogos e saves não são tocados.') && runAction('clear_database', 'Banco limpo', true)}>
                      <Database className="w-4 h-4" />
                      Limpar banco de dados
                    </button>
                  </div>
                  <p className="text-arena-textMuted text-sm mt-2">
                    O Atlas guarda uma cópia em dados/atlas/backups antes de cada uma. Jogos, BIOS e saves nunca são apagados.
                  </p>
                </div>
              </div>
            )}
          </section>
        ))}
      </main>
    </div>
  );
}

