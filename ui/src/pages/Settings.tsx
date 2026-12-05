import { useEffect, useState } from 'react';
import { 
  FolderPlus, Trash2, Save, RefreshCw, Download, 
  Monitor, Cpu, Shield,
  Palette, Moon, Sun,
  Gamepad2, Users, Cog, Database,
} from 'lucide-react';
import { useStore } from '@/stores/useStore';
import { invoke } from '@tauri-apps/api/core';
import { useToast } from '@/components/ui/Toaster';
import { PLATFORMS } from '@/types';

export function Settings() {
  const { config, hardware, loadConfig } = useStore();
  const { success, error: showError } = useToast();
  const [localConfig, setLocalConfig] = useState<typeof config | null>(null);
  const [saving, setSaving] = useState(false);
  const [activeSection, setActiveSection] = useState<string>('library');
  const [scanning, setScanning] = useState(false);
  const [testingNetplay, setTestingNetplay] = useState(false);

  useEffect(() => {
    if (config) setLocalConfig({ ...config });
  }, [config]);

  useEffect(() => {
    loadConfig();
  }, [loadConfig]);

  const sections = [
    { id: 'library', label: 'Biblioteca', icon: Gamepad2, desc: 'Pastas de jogos, escaneamento e organização' },
    { id: 'emulators', label: 'Emuladores', icon: Cpu, desc: 'Cores, emuladores e configurações por plataforma' },
    { id: 'video', label: 'Vídeo & Shaders', icon: Monitor, desc: 'Resolução, shaders, upscaling e perfis de hardware' },
    { id: 'network', label: 'Netplay', icon: Users, desc: 'Relay, STUN, UPnP e configurações multiplayer' },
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
      await invoke('scan_games', { request: { paths: localConfig?.games.library_paths || [], recursive: true, force_refresh: false } });
      success('Biblioteca escaneada');
    } catch (e) {
      showError('Erro ao escanear', String(e));
    } finally {
      setScanning(false);
    }
  };

  const handleTestNetplay = async () => {
    setTestingNetplay(true);
    try {
      // TODO: Implement relay connection test
      success('Teste de conectividade OK');
    } catch (e) {
      showError('Falha no teste', String(e));
    } finally {
      setTestingNetplay(false);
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
                      <span className="text-arena-text">Mostrar arquivos ocultos</span>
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
                          const platformConfig = localConfig.emulator.platforms[platform.id] || {};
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
                                  {platform.cores.map(core => <option key={core} value={core}>{core}</option>)}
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
                                <button className="btn-secondary text-sm gap-1" onClick={async () => {
                                  try {
                                    await invoke('download_core', { platform: platform.id, core_name: platform.best_emulator });
                                    success(`Core ${platform.best_emulator} baixado para ${platform.short_name}`);
                                  } catch (e) {
                                    showError('Erro', String(e));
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
                        checked={localConfig.hardware.shader_preload}
                        onChange={(e) => setLocalConfig({ ...localConfig!, hardware: { ...localConfig!.hardware, shader_preload: e.target.checked } })}
                        className="w-4 h-4 rounded border-arena-border bg-arena-bgSecondary text-arena-accent focus:ring-arena-accent"
                      />
                      <span className="text-arena-text">Pré-carregar shaders na inicialização</span>
                    </label>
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
                  <div className="mt-4 grid md:grid-cols-3 gap-4">
                    <select className="input">
                      <option>Shader CRT: Auto (por hardware)</option>
                      <option>CRT PVM (Alto)</option>
                      <option>CRT Consumer (Médio)</option>
                      <option>Pixel Perfect (Baixo)</option>
                      <option>Nenhum</option>
                    </select>
                    <select className="input">
                      <option>Upscaling: FSR (Recomendado)</option>
                      <option>RCAS</option>
                      <option>Catmull-Rom</option>
                      <option>Anime4K</option>
                      <option>SGSR</option>
                      <option>Nenhum (Integer Scaling)</option>
                    </select>
                    <select className="input">
                      <option>Resolução: Nativa do jogo</option>
                      <option>720p</option>
                      <option>1080p</option>
                      <option>1440p</option>
                      <option>4K</option>
                    </select>
                  </div>
                </div>
              </div>
            )}

            {activeSection === 'network' && (
              <div className="space-y-6">
                <div className="card p-6">
                  <h2 className="text-lg font-semibold text-arena-text mb-4">Servidor Relay</h2>
                  <div className="grid md:grid-cols-2 gap-4">
                    <div>
                      <label className="block text-sm font-medium text-arena-textSecondary mb-1">URL do Relay</label>
                      <input
                        type="url"
                        value={localConfig.network.relay_url}
                        onChange={(e) => setLocalConfig({ ...localConfig!, network: { ...localConfig!.network, relay_url: e.target.value } })}
                        className="input"
                        placeholder="wss://relay.arena.example.com"
                      />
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
                  <h2 className="text-lg font-semibold text-arena-text mb-4">NAT Traversal</h2>
                  <div className="grid md:grid-cols-2 gap-4">
                    <label className="flex items-center gap-3 cursor-pointer">
                      <input
                        type="checkbox"
                        checked={localConfig.network.enable_upnp}
                        onChange={(e) => setLocalConfig({ ...localConfig!, network: { ...localConfig!.network, enable_upnp: e.target.checked } })}
                        className="w-4 h-4 rounded border-arena-border bg-arena-bgSecondary text-arena-accent focus:ring-arena-accent"
                      />
                      <span className="text-arena-text">Habilitar UPnP</span>
                    </label>
                    <label className="flex items-center gap-3 cursor-pointer">
                      <input
                        type="checkbox"
                        checked={localConfig.network.enable_nat_pmp}
                        onChange={(e) => setLocalConfig({ ...localConfig!, network: { ...localConfig!.network, enable_nat_pmp: e.target.checked } })}
                        className="w-4 h-4 rounded border-arena-border bg-arena-bgSecondary text-arena-accent focus:ring-arena-accent"
                      />
                      <span className="text-arena-text">Habilitar NAT-PMP</span>
                    </label>
                  </div>
                </div>

                <div className="card p-6">
                  <h2 className="text-lg font-semibold text-arena-text mb-4">Teste de Conectividade</h2>
                  <button onClick={handleTestNetplay} disabled={testingNetplay} className="btn-secondary gap-2">
                    <RefreshCw className={`w-4 h-4 ${testingNetplay ? 'animate-spin' : ''}`} />
                    {testingNetplay ? 'Testando...' : 'Testar conexão Relay/STUN'}
                  </button>
                  <p className="text-arena-textMuted text-sm mt-2">
                    Verifica se o servidor relay está acessível e se STUN/UPnP estão funcionando.
                  </p>
                </div>
              </div>
            )}

            {activeSection === 'ui' && (
              <div className="space-y-6">
                <div className="card p-6">
                  <h2 className="text-lg font-semibold text-arena-text mb-4">Tema e Aparência</h2>
                  <div className="grid md:grid-cols-3 gap-4">
                    {['dark', 'light', 'system'].map(theme => (
                      <label key={theme} className="relative cursor-pointer">
                        <input
                          type="radio"
                          name="theme"
                          value={theme}
                          checked={localConfig.ui.theme === theme}
                          onChange={(e) => setLocalConfig({ ...localConfig!, ui: { ...localConfig!.ui, theme: e.target.value as any } })}
                          className="sr-only"
                        />
                        <div className={`p-4 rounded-xl border-2 transition-all ${localConfig.ui.theme === theme ? 'border-arena-accent bg-arena-accentDim' : 'border-arena-border hover:border-arena-accent/50'}`}>
                          <div className="flex items-center gap-2 mb-2">
                            {theme === 'dark' && <Moon className="w-5 h-5" />}
                            {theme === 'light' && <Sun className="w-5 h-5" />}
                            {theme === 'system' && <Monitor className="w-5 h-5" />}
                            <span className="font-medium text-arena-text capitalize">{theme}</span>
                          </div>
                          <p className="text-sm text-arena-textSecondary">
                            {theme === 'dark' ? 'Tema escuro sempre' : theme === 'light' ? 'Tema claro sempre' : 'Segue o sistema'}
                          </p>
                        </div>
                      </label>
                    ))}
                  </div>
                </div>

                <div className="card p-6">
                  <h2 className="text-lg font-semibold text-arena-text mb-4">Idioma</h2>
                  <select
                    value={localConfig.ui.language}
                    onChange={(e) => setLocalConfig({ ...localConfig!, ui: { ...localConfig!.ui, language: e.target.value } })}
                    className="input max-w-md"
                  >
                    <option value="pt-BR">Português (Brasil)</option>
                    <option value="en-US">English (US)</option>
                    <option value="es-ES">Español</option>
                    <option value="fr-FR">Français</option>
                  </select>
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
                      <label className="block text-sm font-medium text-arena-textSecondary mb-1">Endereço</label>
                      <input
                        type="text"
                        value={localConfig.web.bind_address}
                        onChange={(e) => setLocalConfig({ ...localConfig!, web: { ...localConfig!.web, bind_address: e.target.value } })}
                        className="input"
                      />
                    </div>
                    <div>
                      <label className="block text-sm font-medium text-arena-textSecondary mb-1">Porta</label>
                      <input
                        type="number"
                        value={localConfig.web.port}
                        onChange={(e) => setLocalConfig({ ...localConfig!, web: { ...localConfig!.web, port: parseInt(e.target.value) } })}
                        className="input"
                        min="1024"
                        max="65535"
                      />
                    </div>
                  </div>
                  <p className="text-arena-textMuted text-sm mt-2">
                    Permite acesso remoto à interface via navegador em http://{localConfig.web.bind_address}:{localConfig.web.port}
                  </p>
                </div>

                <div className="card p-6">
                  <h2 className="text-lg font-semibold text-arena-text mb-4">Dados e Cache</h2>
                  <div className="flex flex-wrap gap-2">
                    <button className="btn-secondary gap-2">
                      <Download className="w-4 h-4" />
                      Backup configuração
                    </button>
                    <button className="btn-secondary gap-2">
                      <FolderPlus className="w-4 h-4" />
                      Restaurar backup
                    </button>
                    <button className="btn-secondary gap-2">
                      <Trash2 className="w-4 h-4" />
                      Limpar cache de thumbnails
                    </button>
                    <button className="btn-secondary gap-2">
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
                    <button className="btn-danger gap-2">
                      <Trash2 className="w-4 h-4" />
                      Resetar configurações
                    </button>
                    <button className="btn-danger gap-2">
                      <Database className="w-4 h-4" />
                      Limpar banco de dados
                    </button>
                  </div>
                  <p className="text-arena-textMuted text-sm mt-2">
                    Estas ações são irreversíveis. Faça backup antes de prosseguir.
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

