import { Outlet, NavLink, useLocation } from 'react-router-dom';
import { useState, useEffect } from 'react';
import { 
  Gamepad2, Settings, 
  Home, ChevronLeft, ChevronRight, Monitor,
  Users, HelpCircle
} from 'lucide-react';
import { useStore } from '@/stores/useStore';
import { invoke } from '@tauri-apps/api/core';

// O repositório de verdade (a 0.1 apontava para github.com/atlasgames/arena, que não é do projeto).
const DOCS_URL = 'https://github.com/DOOK3DS/atlas-games#readme';

// Dentro da janela do Tauri um link comum abriria a página no lugar do Atlas: vai para o navegador do sistema.
function openDocs(e: React.MouseEvent) {
  e.preventDefault();
  invoke('open_external', { url: DOCS_URL }).catch(() => window.open(DOCS_URL, '_blank'));
}

export function Layout() {
  const location = useLocation();
  const [sidebarOpen, setSidebarOpen] = useState(true);
  const [isFullscreen, setIsFullscreen] = useState(false);
  const { hardware, loadHardware } = useStore();

  // O painel de hardware ficava em "Detectando..." para sempre: ninguém pedia os dados ao Rust.
  useEffect(() => { loadHardware(); }, [loadHardware]);

  useEffect(() => {
    // Check if window is fullscreen
    const checkFullscreen = async () => {
      try {
        const fullscreen = await invoke<boolean>('is_fullscreen');
        setIsFullscreen(fullscreen);
      } catch (e) {
        console.error('Failed to check fullscreen:', e);
      }
    };
    checkFullscreen();
  }, []);

  const navigation = [
    { path: '/home', label: 'Início', icon: Home },
    { path: '/library', label: 'Biblioteca', icon: Gamepad2 },
    { path: '/netplay', label: 'Netplay', icon: Users },
    { path: '/settings', label: 'Configurações', icon: Settings },
  ];

  const toggleSidebar = () => setSidebarOpen(!sidebarOpen);
  const toggleFullscreen = async () => {
    try {
      await invoke('toggle_fullscreen');
      setIsFullscreen(!isFullscreen);
    } catch (e) {
      console.error('Failed to toggle fullscreen:', e);
    }
  };

  return (
    <div className="flex h-screen bg-arena-bg overflow-hidden">
      {/* Sidebar */}
      <aside
        className={`fixed left-0 top-0 z-40 h-full transition-all duration-300 ease-in-out bg-arena-bgSecondary border-r border-arena-border flex flex-col ${
          sidebarOpen ? 'w-64' : 'w-20'
        }`}
        aria-label="Navegação principal"
      >
        {/* Logo */}
        <div className="flex items-center justify-between h-16 px-4 border-b border-arena-border">
          <div className="flex items-center gap-3">
            <div className="w-8 h-8 rounded-lg bg-gradient-to-br from-arena-accent to-arena-info flex items-center justify-center">
              <Gamepad2 className="w-5 h-5 text-arena-bg" />
            </div>
            {sidebarOpen && (
              <span className="font-bold text-lg text-arena-text whitespace-nowrap">
                Atlas Games
              </span>
            )}
          </div>
          <button
            onClick={toggleSidebar}
            className="p-2 rounded-lg text-arena-textSecondary hover:text-arena-text hover:bg-arena-bgTerritory transition-colors"
            aria-label={sidebarOpen ? 'Recolher sidebar' : 'Expandir sidebar'}
            aria-expanded={sidebarOpen}
          >
            {sidebarOpen ? <ChevronLeft className="w-5 h-5" /> : <ChevronRight className="w-5 h-5" />}
          </button>
        </div>

        {/* Navigation */}
        <nav className="flex-1 py-4 px-2 overflow-y-auto" aria-label="Menu principal">
          <ul className="space-y-1" role="list">
            {navigation.map((item) => {
              const isActive = location.pathname.startsWith(item.path);
              return (
                <li key={item.path}>
                  <NavLink
                    to={item.path}
                    className={({ isActive }) =>
                      `flex items-center gap-3 px-3 py-2.5 rounded-lg transition-all duration-200 ${
                        isActive
                          ? 'bg-arena-accentDim text-arena-accent font-medium'
                          : 'text-arena-textSecondary hover:text-arena-text hover:bg-arena-bgTerritory'
                      }`
                    }
                    aria-current={isActive ? 'page' : undefined}
                  >
                    <item.icon className="w-5 h-5 flex-shrink-0" aria-hidden="true" />
                    {sidebarOpen && <span className="font-medium">{item.label}</span>}
                  </NavLink>
                </li>
              );
            })}
          </ul>

          {/* Divider */}
          {sidebarOpen && (
            <div className="my-4 border-t border-arena-border" />
          )}

          {/* System Info */}
          {sidebarOpen && (
            <div className="px-2 space-y-2">
              <div className="px-3 py-2 bg-arena-bgTerritory rounded-lg border border-arena-border">
                <div className="flex items-center gap-2 text-xs text-arena-textMuted mb-2">
                  <Monitor className="w-4 h-4" />
                  <span>Hardware</span>
                </div>
                <div className="grid grid-cols-2 gap-2 text-xs">
                  <div>
                    <span className="text-arena-textMuted">GPU: </span>
                    <span className="text-arena-text truncate block">{hardware?.gpu_name || 'Detectando...'}</span>
                  </div>
                  <div>
                    <span className="text-arena-textMuted">Score: </span>
                    <span className="text-arena-accent font-medium">{hardware?.hardware_score || '?'}/5</span>
                  </div>
                  <div>
                    <span className="text-arena-textMuted">RAM: </span>
                    <span className="text-arena-text">{hardware ? hardware.total_memory_gb.toFixed(1) : '?'} GB</span>
                  </div>
                  <div>
                    <span className="text-arena-textMuted">CPU: </span>
                    <span className="text-arena-text truncate block">{hardware?.cpu_cores || '?'} cores</span>
                  </div>
                </div>
              </div>
            </div>
          )}
        </nav>

        {/* Bottom Actions */}
        <div className="p-4 border-t border-arena-border">
          {sidebarOpen ? (
            <div className="space-y-2">
              <button
                onClick={toggleFullscreen}
                className="w-full flex items-center gap-3 px-3 py-2.5 rounded-lg text-arena-textSecondary hover:text-arena-text hover:bg-arena-bgTerritory transition-colors"
              >
                <Monitor className="w-5 h-5" />
                <span>{isFullscreen ? 'Sair tela cheia' : 'Tela cheia'}</span>
              </button>
              <a
                href={DOCS_URL}
                onClick={openDocs}
                className="w-full flex items-center gap-3 px-3 py-2.5 rounded-lg text-arena-textSecondary hover:text-arena-info hover:bg-arena-bgTerritory transition-colors"
              >
                <HelpCircle className="w-5 h-5" />
                <span>Documentação</span>
              </a>
            </div>
          ) : (
            <div className="flex flex-col items-center space-y-2">
              <button
                onClick={toggleFullscreen}
                className="p-2.5 rounded-lg text-arena-textSecondary hover:text-arena-text hover:bg-arena-bgTerritory transition-colors"
                title={isFullscreen ? 'Sair tela cheia' : 'Tela cheia'}
              >
                <Monitor className="w-5 h-5" />
              </button>
              <a
                href={DOCS_URL}
                onClick={openDocs}
                className="p-2.5 rounded-lg text-arena-textSecondary hover:text-arena-info hover:bg-arena-bgTerritory transition-colors"
                title="Documentação"
              >
                <HelpCircle className="w-5 h-5" />
              </a>
            </div>
          )}
        </div>
      </aside>

      {/* Main Content */}
      <main
        className={`flex-1 flex flex-col overflow-hidden transition-all duration-300 ${
          sidebarOpen ? 'ml-64' : 'ml-20'
        }`}
      >
        {/* Top Bar */}
        <header className="h-14 px-6 border-b border-arena-bgTerritory bg-arena-bgSecondary/80 backdrop-blur-lg flex items-center justify-between z-30">
          <div className="flex items-center gap-4">
            <h1 className="text-xl font-semibold text-arena-text truncate">
              {navigation.find(n => location.pathname.startsWith(n.path))?.label || 'Atlas Games'}
            </h1>
          </div>
          
          <div className="flex items-center gap-3">
            {/* Global Search */}
            <div className="relative hidden sm:block">
              <input
                type="search"
                placeholder="Buscar jogos... (Ctrl+K)"
                className="input w-64 pl-10 pr-4"
                aria-label="Buscar jogos"
              />
              <svg className="absolute left-3 top-1/2 -translate-y-1/2 w-5 h-5 text-arena-textMuted" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
              </svg>
            </div>

            {/* Window Controls (handled by Tauri) */}
            <div className="flex items-center gap-1">
              <button className="p-2 rounded-lg text-arena-textSecondary hover:text-arena-text hover:bg-arena-bgTerritory transition-colors" title="Minimizar">
                <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M20 12H4" />
                </svg>
              </button>
              <button className="p-2 rounded-lg text-arena-textSecondary hover:text-arena-text hover:bg-arena-bgTerritory transition-colors" title={isFullscreen ? 'Restaurar' : 'Maximizar'}>
                <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  {isFullscreen ? (
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 3h6v6H9V3zm8 10h-6v6h6v-6zm-8 8h6v6H9v-6z" />
                  ) : (
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 8V4h4M20 12h4v4M4 16v4h4" />
                  )}
                </svg>
              </button>
              <button className="p-2 rounded-lg text-arena-textSecondary hover:text-arena-danger hover:bg-red-500/10 transition-colors" title="Fechar">
                <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
                </svg>
              </button>
            </div>
          </div>
        </header>

        {/* Page Content */}
        <div className="flex-1 overflow-y-auto p-6">
          <Outlet />
        </div>
      </main>
    </div>
  );
}