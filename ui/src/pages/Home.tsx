import { useEffect } from 'react';
import { Link } from 'react-router-dom';
import { Gamepad2, Users, Settings, Zap, Shield, Globe, ArrowRight, Clock, Star, Link2 } from 'lucide-react';
import { useStore } from '@/stores/useStore';
import { PLATFORMS } from '@/types';
import { GameCard } from '@/components/game/GameCard';
import { LoadingSkeleton } from '@/components/ui/LoadingPage';

export function Home() {
  const { games, numbers, recentGames, loading, loadGames, loadRecentGames, loadNumbers, launchGame } = useStore();

  useEffect(() => {
    loadGames({ page_size: 8 });
    loadRecentGames();
    loadNumbers();
  }, [loadGames, loadRecentGames, loadNumbers]);

  const featuredGames = games.slice(0, 4);
  const stats = [
    // Contados no Rust sobre a biblioteca toda (a 0.1 contava os 8 jogos carregados aqui).
    { label: 'Jogos na biblioteca', value: numbers?.games ?? 0, icon: Gamepad2, color: 'text-arena-accent' },
    { label: 'Favoritos', value: numbers?.favorites ?? 0, icon: Star, color: 'text-yellow-400' },
    { label: 'Já jogados', value: numbers?.played ?? 0, icon: Clock, color: 'text-arena-info' },
    { label: 'Plataformas', value: numbers?.platforms ?? 0, icon: Globe, color: 'text-arena-warning' },
  ];

  const features = [
    { icon: Zap, title: 'Performance Nativa', desc: 'Rust + Tauri 2 para inicialização instantânea e uso mínimo de memória' },
    { icon: Gamepad2, title: `${PLATFORMS.length} Consoles`, desc: 'Do Atari 2600 ao PS3, Arcade e PC, com o core escolhido pela nota do computador' },
    { icon: Users, title: 'Netplay', desc: 'Código de 7 letras na rede local, ou um servidor de partidas seu (atlas relay)' },
    { icon: Shield, title: 'Shaders', desc: 'FSR, Catmull-Rom, Pixel Perfect e CRT, escolhidos pela nota do computador ou por jogo' },
    { icon: Link2, title: 'Junto com o ARENA', desc: 'Com o ARENA aberto, a biblioteca, os favoritos e o Jogar são os dele: duas partes de uma coisa só' },
    { icon: Settings, title: 'Perfis por Jogo', desc: 'Configurações individuais de emulator, core, shader, controller por título' },
    { icon: Globe, title: 'Interface Moderna', desc: 'React + TypeScript + Tailwind, responsiva, acessível, tema escuro nativo' },
  ];

  return (
    <div className="space-y-8 animate-in">
      {/* Hero Section */}
      <section className="relative overflow-hidden rounded-2xl bg-gradient-to-br from-arena-bgSecondary via-arena-bgTerritory to-arena-bg border border-arena-border p-8 lg:p-12">
        <div className="relative z-10 max-w-3xl">
          <div className="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-arena-accentDim text-arena-accent text-sm font-medium mb-4">
            <span className="relative flex h-2 w-2">
              <span className="animate-ping absolute inline-flex h-full w-full rounded-full bg-arena-accent opacity-75"></span>
              <span className="relative inline-flex rounded-full h-2 w-2 bg-arena-accent"></span>
            </span>
            Versão 0.2.0 • Rust + Tauri 2 • Native Performance
          </div>
          <h1 className="text-4xl lg:text-5xl font-bold text-arena-text mb-4 tracking-tight">
            Sua biblioteca retro, <span className="text-arena-accent">nativa</span> e unificada
          </h1>
          <p className="text-lg text-arena-textSecondary mb-6 max-w-xl">
            O Atlas Games organiza, configura e abre seus jogos, do Atari 2600 ao PS3, com o RetroArch,
            shaders e netplay. Com o ARENA aberto, ele usa a biblioteca do ARENA.
          </p>
          <div className="flex flex-wrap gap-3">
            <Link to="/library" className="btn-primary group">
              <Gamepad2 className="w-5 h-5" />
              Explorar Biblioteca
              <ArrowRight className="w-4 h-4 transition-transform group-hover:translate-x-1" />
            </Link>
            <Link to="/settings" className="btn-secondary">
              <Settings className="w-5 h-5" />
              Configurar
            </Link>
          </div>
        </div>
        
        {/* Decorative background elements */}
        <div className="absolute top-0 right-0 w-96 h-96 bg-gradient-to-bl from-arena-accent/10 to-transparent rounded-full blur-3xl -translate-x-1/2 translate-y-1/2 pointer-events-none" />
        <div className="absolute bottom-0 left-0 w-72 h-72 bg-gradient-to-tr from-arena-info/10 to-transparent rounded-full blur-3xl translate-x-1/2 -translate-y-1/2 pointer-events-none" />
      </section>

      {/* Stats */}
      <section className="grid grid-cols-2 lg:grid-cols-4 gap-4">
        {stats.map((stat, i) => (
          <div key={i} className="card p-6 group">
            <div className="flex items-center gap-4">
              <div className={`p-3 rounded-xl bg-arena-bgTerritory ${stat.color}`}>
                <stat.icon className="w-6 h-6" />
              </div>
              <div>
                <p className="text-3xl font-bold text-arena-text tabular-nums">{stat.value}</p>
                <p className="text-sm text-arena-textSecondary">{stat.label}</p>
              </div>
            </div>
            <div className="absolute inset-0 bg-gradient-to-r from-arena-accent/5 to-transparent opacity-0 group-hover:opacity-100 transition-opacity duration-300 pointer-events-none rounded-xl" />
          </div>
        ))}
      </section>

      {/* Featured Games */}
      {(featuredGames.length > 0 || recentGames.length > 0) && (
        <section>
          <div className="flex items-center justify-between mb-6">
            <h2 className="text-2xl font-bold text-arena-text">Continue Jogando</h2>
            <Link to="/library" className="text-arena-accent hover:underline text-sm font-medium flex items-center gap-1">
              Ver todos
              <ArrowRight className="w-4 h-4" />
            </Link>
          </div>
          <div className="grid grid-cols-2 md:grid-cols-4 lg:grid-cols-5 gap-4">
            {recentGames.slice(0, 5).map((game) => (
              <GameCard key={game.id} game={game} onLaunch={launchGame} />
            ))}
            {recentGames.length === 0 && featuredGames.length > 0 && 
              featuredGames.map((game) => (
                <GameCard key={game.id} game={game} onLaunch={launchGame} />
              ))
            }
            {recentGames.length === 0 && featuredGames.length === 0 && !loading && (
              <div className="col-span-full card p-8 text-center">
                <Gamepad2 className="w-12 h-12 text-arena-textMuted mx-auto mb-4" />
                <h3 className="text-lg font-medium text-arena-text mb-1">Nenhum jogo encontrado</h3>
                <p className="text-arena-textSecondary mb-4">Adicione pastas de jogos nas configurações para começar</p>
                <Link to="/settings" className="btn-primary inline-flex">
                  <Settings className="w-4 h-4" />
                  Configurar pastas
                </Link>
              </div>
            )}
            {loading && Array.from({ length: 5 }).map((_, i) => (
              <LoadingSkeleton key={i} className="aspect-[3/4] rounded-xl" />
            ))}
          </div>
        </section>
      )}

      {/* Features */}
      <section>
        <h2 className="text-2xl font-bold text-arena-text mb-6">Por que o Atlas Games?</h2>
        <div className="grid md:grid-cols-2 lg:grid-cols-3 gap-4">
          {features.map((feature, i) => (
            <div key={i} className="card p-6 group h-full">
              <div className="p-3 rounded-xl bg-arena-bgTerritory text-arena-accent mb-4 w-fit group-hover:scale-110 transition-transform">
                <feature.icon className="w-6 h-6" />
              </div>
              <h3 className="text-lg font-semibold text-arena-text mb-2">{feature.title}</h3>
              <p className="text-arena-textSecondary">{feature.desc}</p>
            </div>
          ))}
        </div>
      </section>

      {/* Platforms */}
      <section>
        <h2 className="text-2xl font-bold text-arena-text mb-6">Plataformas Suportadas</h2>
        <div className="grid grid-cols-3 md:grid-cols-4 lg:grid-cols-6 xl:grid-cols-8 gap-3">
          {PLATFORMS.map((platform) => (
            <Link 
              key={platform.id} 
              to={`/library/${platform.id}`}
              className="card p-4 text-center group hover:border-arena-accentDim transition-all"
            >
              <div className="w-12 h-12 mx-auto mb-3 rounded-xl flex items-center justify-center text-2xl bg-gradient-to-br" 
                   style={{ background: `linear-gradient(135deg, ${platform.color}20, ${platform.color}40)` }}>
                <span>{platform.icon}</span>
              </div>
              <h4 className="font-medium text-arena-text text-sm truncate">{platform.short_name}</h4>
              <p className="text-xs text-arena-textMuted truncate">{platform.name}</p>
            </Link>
          ))}
        </div>
      </section>

      {/* CTA */}
      <section className="relative rounded-2xl bg-gradient-to-r from-arena-accent/20 to-arena-info/20 border border-arena-accent/30 p-8 lg:p-12 text-center">
        <div className="relative z-10 max-w-2xl mx-auto">
          <h2 className="text-3xl font-bold text-arena-text mb-4">Pronto para jogar?</h2>
          <p className="text-arena-textSecondary mb-6">
            Configure suas pastas de jogos, baixe os cores necessários e comece a jogar em minutos.
            Tudo offline, sem telemetria, 100% seu.
          </p>
          <Link to="/settings" className="btn-primary inline-flex items-center gap-2">
            <Settings className="w-5 h-5" />
            Começar configuração
          </Link>
        </div>
        <div className="absolute inset-0 bg-gradient-to-r from-arena-accent/10 to-arena-info/10 rounded-2xl blur-xl pointer-events-none" />
      </section>
    </div>
  );
}