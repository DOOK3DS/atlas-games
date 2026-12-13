// Re-export types from store
export type { Config, EmulatorConfig, HardwareInfo, GameInfo, GameListParams, LaunchOptions, GamePage, LibraryNumbers } from '@/stores/useStore';
import type { GameInfo } from '@/stores/useStore';

/** A capa vem do servidor local do Atlas (127.0.0.1:8778). Na 0.1 apontava para a 8777, que é a porta do ARENA. */
export function coverUrl(game: Pick<GameInfo, 'cover_hash'>, port = 8778): string | undefined {
  return game.cover_hash ? `http://127.0.0.1:${port}/api/v1/capa/${encodeURIComponent(game.cover_hash)}` : undefined;
}

/** Formatos do Rust que a tela usa (crates/arena-web/src/servicos.rs e crates/arena-core/src/consoles.rs). */
export interface ConsoleInfo {
  id: string;
  nome: string;
  extensoes: string[];
  nucleos: string[];
  externo: string | null;
  jogadores_max: number;
}

export interface BiosStatus {
  nome: string;
  arquivo: string;
  existe: boolean;
  md5_correto: boolean | null;
}

export interface ShaderInfo {
  id: string;
  nome: string;
}

export interface GameSettings {
  core: string | null;
  fullscreen: boolean | null;
  shader: string | null;
}

export interface GameDetails {
  game: GameInfo;
  available_cores: string[];
  settings: GameSettings;
  shaders: ShaderInfo[];
  bios: BiosStatus[];
}

export interface RelaySession {
  id: string;
  code: string;
  game_id: string;
  host_id: string;
  players: RelayPlayer[];
  max_players: number;
  status: 'waiting' | 'active' | 'ended';
  created_at: string;
  relay_url: string;
}

export interface RelayPlayer {
  id: string;
  name: string;
  is_host: boolean;
  connected: boolean;
  latency_ms: number;
}

export interface EmulatorInfo {
  name: string;
  version: string;
  platforms: string[];
  cores: CoreInfo[];
  path: string | null;
  installed: boolean;
}

export interface CoreInfo {
  name: string;
  platform: string;
  version: string;
  description: string | null;
  author: string | null;
  url: string | null;
  installed: boolean;
  path: string | null;
  size_mb: number;
}

export interface ScanProgress {
  current_path: string;
  files_found: number;
  games_found: number;
  progress: number;
  status: 'scanning' | 'identifying' | 'fetching_metadata' | 'complete' | 'error';
  error: string | null;
}

export interface SettingsSection {
  id: string;
  label: string;
  icon: React.ComponentType<{ className?: string }>;
  description: string;
}

export interface PlatformInfo {
  id: string;
  name: string;
  short_name: string;
  manufacturer: string;
  release_year: number | null;
  generation: number | null;
  media_type: string;
  cpu: string | null;
  gpu: string | null;
  memory: string | null;
  best_emulator: string;
  cores: string[];
  extensions: string[];
  color: string;
  icon: string;
}

export const PLATFORMS: PlatformInfo[] = [
  { id: 'nes', name: 'Nintendo Entertainment System', short_name: 'NES', manufacturer: 'Nintendo', release_year: 1983, generation: 3, media_type: 'Cartridge', cpu: 'Ricoh 2A03 (6502)', gpu: 'PPU', memory: '2 KB RAM + 2 KB VRAM', best_emulator: 'mesen', cores: ['mesen', 'nestopia', 'fceumm', 'quicknes'], extensions: ['.nes', '.unf', '.fds'], color: '#E60012', icon: '🎮' },
  { id: 'snes', name: 'Super Nintendo Entertainment System', short_name: 'SNES', manufacturer: 'Nintendo', release_year: 1990, generation: 4, media_type: 'Cartridge', cpu: 'Ricoh 5A22 (65C816)', gpu: 'PPU', memory: '128 KB RAM + 64 KB VRAM', best_emulator: 'snes9x', cores: ['snes9x', 'bsnes', 'mesen-s', 'higan'], extensions: ['.sfc', '.smc', '.fig', '.swc'], color: '#8B0000', icon: '🎮' },
  { id: 'n64', name: 'Nintendo 64', short_name: 'N64', manufacturer: 'Nintendo', release_year: 1996, generation: 5, media_type: 'Cartridge', cpu: 'MIPS R4300i (64-bit)', gpu: 'Reality Coprocessor', memory: '4 MB RDRAM (8 MB w/ Expansion)', best_emulator: 'mupen64plus', cores: ['mupen64plus', 'parallel', 'ares'], extensions: ['.z64', '.n64', '.v64'], color: '#0078D7', icon: '🎮' },
  { id: 'gamecube', name: 'Nintendo GameCube', short_name: 'GC', manufacturer: 'Nintendo', release_year: 2001, generation: 6, media_type: 'Mini DVD', cpu: 'PowerPC Gekko', gpu: 'ATI Flipper', memory: '24 MB 1T-SRAM + 16 MB DRAM', best_emulator: 'dolphin', cores: ['dolphin'], extensions: ['.iso', '.gcm', '.ciso', '.gcz', '.wbfs'], color: '#6B4226', icon: '🎮' },
  { id: 'wii', name: 'Nintendo Wii', short_name: 'Wii', manufacturer: 'Nintendo', release_year: 2006, generation: 7, media_type: 'DVD', cpu: 'PowerPC Broadway', gpu: 'ATI Hollywood', memory: '88 MB MEM2', best_emulator: 'dolphin', cores: ['dolphin'], extensions: ['.iso', '.wbfs', '.ciso', '.gcz'], color: '#FFFFFF', icon: '🎮' },
  { id: 'gameboy', name: 'Game Boy / Color', short_name: 'GB/C', manufacturer: 'Nintendo', release_year: 1989, generation: 4, media_type: 'Cartridge', cpu: 'Sharp LR35902 (Z80)', gpu: 'PPU', memory: '8 KB RAM + 8 KB VRAM', best_emulator: 'sameboy', cores: ['sameboy', 'gambatte', 'tgbdual'], extensions: ['.gb', '.gbc', '.sgb'], color: '#0F3460', icon: '🎮' },
  { id: 'gba', name: 'Game Boy Advance', short_name: 'GBA', manufacturer: 'Nintendo', release_year: 2001, generation: 6, media_type: 'Cartridge', cpu: 'ARM7TDMI (32-bit)', gpu: 'Custom', memory: '256 KB + 96 KB VRAM', best_emulator: 'mgba', cores: ['mgba', 'vbam', 'gpSP'], extensions: ['.gba'], color: '#1A5C2E', icon: '🎮' },
  { id: 'ds', name: 'Nintendo DS', short_name: 'NDS', manufacturer: 'Nintendo', release_year: 2004, generation: 7, media_type: 'Cartridge', cpu: 'ARM9 + ARM7', gpu: '2D/3D Engine', memory: '4 MB RAM', best_emulator: 'melonds', cores: ['melonds', 'desmume', 'drastic'], extensions: ['.nds', '.dsi', '.ids'], color: '#E60012', icon: '🎮' },
  { id: '3ds', name: 'Nintendo 3DS', short_name: '3DS', manufacturer: 'Nintendo', release_year: 2011, generation: 8, media_type: 'Cartridge', cpu: 'ARM11 MPCore (dual) + ARM9', gpu: 'PICA200', memory: '128 MB FCRAM', best_emulator: 'citra', cores: ['citra'], extensions: ['.3ds', '.cia', '.cci'], color: '#FF0000', icon: '🎮' },
  { id: 'switch', name: 'Nintendo Switch', short_name: 'Switch', manufacturer: 'Nintendo', release_year: 2017, generation: 9, media_type: 'Cartridge', cpu: 'ARM Cortex-A57 (quad)', gpu: 'NVIDIA Maxwell', memory: '4 GB LPDDR4', best_emulator: 'ryujinx', cores: ['ryujinx', 'yuzu'], extensions: ['.xci', '.nsp', '.nca'], color: '#E60012', icon: '🎮' },
  { id: 'psx', name: 'PlayStation', short_name: 'PS1', manufacturer: 'Sony', release_year: 1994, generation: 5, media_type: 'CD-ROM', cpu: 'MIPS R3000A', gpu: 'GPU', memory: '2 MB RAM + 1 MB VRAM', best_emulator: 'duckstation', cores: ['duckstation', 'pcsx-rearmed', 'beetle-psx', 'swanstation'], extensions: ['.bin', '.cue', '.iso', '.img', '.pbp', '.chd'], color: '#003791', icon: '🎮' },
  { id: 'ps2', name: 'PlayStation 2', short_name: 'PS2', manufacturer: 'Sony', release_year: 2000, generation: 6, media_type: 'DVD', cpu: 'MIPS EE (128-bit)', gpu: 'GS', memory: '32 MB RDRAM + 4 MB VRAM', best_emulator: 'pcsx2', cores: ['pcsx2', 'dobie'], extensions: ['.iso', '.bin', '.img', '.mdf', '.chd'], color: '#003791', icon: '🎮' },
  { id: 'psp', name: 'PlayStation Portable', short_name: 'PSP', manufacturer: 'Sony', release_year: 2004, generation: 7, media_type: 'UMD', cpu: 'MIPS Allegrex (32-bit)', gpu: 'GE', memory: '32 MB RAM + 2 MB VRAM', best_emulator: 'ppsspp', cores: ['ppsspp'], extensions: ['.iso', '.cso', '.pbp', '.chd'], color: '#003791', icon: '🎮' },
  { id: 'ps3', name: 'PlayStation 3', short_name: 'PS3', manufacturer: 'Sony', release_year: 2006, generation: 7, media_type: 'Blu-ray', cpu: 'Cell Broadband Engine', gpu: 'RSX Reality Synthesizer', memory: '256 MB XDR + 256 MB GDDR3', best_emulator: 'rpcs3', cores: ['rpcs3'], extensions: ['.iso', '.pkg', '.ps3', '.elf', '.self'], color: '#003791', icon: '🎮' },
  { id: 'genesis', name: 'Sega Genesis / Mega Drive', short_name: 'MD', manufacturer: 'Sega', release_year: 1988, generation: 4, media_type: 'Cartridge', cpu: 'Motorola 68000 + Z80', gpu: 'VDP', memory: '64 KB RAM + 64 KB VRAM', best_emulator: 'genesis-plus-gx', cores: ['genesis-plus-gx', 'blastem', 'pico'], extensions: ['.md', '.gen', '.smd', '.bin'], color: '#0099CC', icon: '🎮' },
  { id: 'saturn', name: 'Sega Saturn', short_name: 'Saturn', manufacturer: 'Sega', release_year: 1994, generation: 5, media_type: 'CD-ROM', cpu: '2x SH-2 + SH-1', gpu: 'VDP1 + VDP2', memory: '2 MB RAM + 1.5 MB VRAM', best_emulator: 'beetle-saturn', cores: ['beetle-saturn', 'yabause', 'kronos'], extensions: ['.cue', '.iso', '.chd', '.mdf'], color: '#0099CC', icon: '🎮' },
  { id: 'dreamcast', name: 'Sega Dreamcast', short_name: 'DC', manufacturer: 'Sega', release_year: 1998, generation: 6, media_type: 'GD-ROM', cpu: 'SH-4', gpu: 'PowerVR2', memory: '16 MB RAM + 8 MB VRAM', best_emulator: 'flycast', cores: ['flycast', 'redream'], extensions: ['.gdi', '.cdi', '.chd', '.iso'], color: '#0099CC', icon: '🎮' },
  { id: 'gamegear', name: 'Sega Game Gear', short_name: 'GG', manufacturer: 'Sega', release_year: 1990, generation: 4, media_type: 'Cartridge', cpu: 'Z80', gpu: 'VDP', memory: '8 KB RAM + 16 KB VRAM', best_emulator: 'genesis-plus-gx', cores: ['genesis-plus-gx', 'sms-plus'], extensions: ['.gg', '.sms'], color: '#0099CC', icon: '🎮' },
  { id: 'xbox', name: 'Xbox', short_name: 'Xbox', manufacturer: 'Microsoft', release_year: 2001, generation: 6, media_type: 'DVD', cpu: 'Intel Pentium III (733 MHz)', gpu: 'NVIDIA NV2A', memory: '64 MB DDR', best_emulator: 'xemu', cores: ['xemu'], extensions: ['.iso', '.xbe', '.chd'], color: '#107C10', icon: '🎮' },
  { id: 'xbox360', name: 'Xbox 360', short_name: 'X360', manufacturer: 'Microsoft', release_year: 2005, generation: 7, media_type: 'DVD', cpu: 'PowerPC Tri-Core', gpu: 'ATI Xenos', memory: '512 MB GDDR3', best_emulator: 'xenia', cores: ['xenia'], extensions: ['.iso', '.xex', '.chd'], color: '#107C10', icon: '🎮' },
  { id: 'arcade', name: 'Arcade (MAME/FBNeo)', short_name: 'Arcade', manufacturer: 'Various', release_year: null, generation: null, media_type: 'PCB/ROM', cpu: 'Various', gpu: 'Various', memory: 'Various', best_emulator: 'mame', cores: ['mame', 'fbneo', 'mame2003', 'mame2010', 'finalburn-neo'], extensions: ['.zip', '.7z', '.chd'], color: '#FF6600', icon: '🕹️' },
  { id: 'pc', name: 'PC (DOS/Windows)', short_name: 'PC', manufacturer: 'Various', release_year: null, generation: null, media_type: 'Floppy/CD/DVD/Digital', cpu: 'x86/x64', gpu: 'Various', memory: 'Various', best_emulator: 'dosbox', cores: ['dosbox-pure', 'dosbox-staging', 'box86', 'wine'], extensions: ['.exe', '.bat', '.com', '.conf', '.iso', '.img'], color: '#0078D7', icon: '💻' },
  { id: '3do', name: '3DO Interactive Multiplayer', short_name: '3DO', manufacturer: 'Panasonic', release_year: 1993, generation: 5, media_type: 'CD-ROM', cpu: 'ARM60', gpu: 'Custom', memory: '2 MB RAM + 1 MB VRAM', best_emulator: 'opera', cores: ['opera'], extensions: ['.iso', '.chd', '.cue'], color: '#B8860B', icon: '💿' },
  { id: 'atari2600', name: 'Atari 2600', short_name: '2600', manufacturer: 'Atari', release_year: 1977, generation: 2, media_type: 'Cartridge', cpu: 'MOS 6507', gpu: 'TIA', memory: '128 B RAM', best_emulator: 'stella', cores: ['stella'], extensions: ['.a26', '.bin'], color: '#B22222', icon: '🕹️' },
  { id: 'atari7800', name: 'Atari 7800', short_name: '7800', manufacturer: 'Atari', release_year: 1986, generation: 3, media_type: 'Cartridge', cpu: 'Sally (6502)', gpu: 'MARIA', memory: '4 KB RAM', best_emulator: 'prosystem', cores: ['prosystem'], extensions: ['.a78'], color: '#B22222', icon: '🕹️' },
  { id: 'lynx', name: 'Atari Lynx', short_name: 'Lynx', manufacturer: 'Atari', release_year: 1989, generation: 4, media_type: 'Cartridge', cpu: '65SC02', gpu: 'Suzy', memory: '64 KB RAM', best_emulator: 'handy', cores: ['handy'], extensions: ['.lnx'], color: '#B22222', icon: '🎮' },
  { id: 'ngp', name: 'Neo Geo Pocket / Color', short_name: 'NGP', manufacturer: 'SNK', release_year: 1998, generation: 5, media_type: 'Cartridge', cpu: 'Toshiba TLCS-900H', gpu: 'K1GE', memory: '12 KB RAM', best_emulator: 'mednafen_ngp', cores: ['mednafen_ngp'], extensions: ['.ngp', '.ngc'], color: '#1E90FF', icon: '🎮' },
  { id: 'pce', name: 'PC Engine / TurboGrafx-16', short_name: 'PCE', manufacturer: 'NEC', release_year: 1987, generation: 4, media_type: 'HuCard/CD', cpu: 'HuC6280', gpu: 'HuC6270', memory: '8 KB RAM + 64 KB VRAM', best_emulator: 'mednafen_pce_fast', cores: ['mednafen_pce_fast'], extensions: ['.pce', '.cue', '.chd'], color: '#FF8C00', icon: '🎮' },
  { id: 'wswan', name: 'WonderSwan / Color', short_name: 'WS', manufacturer: 'Bandai', release_year: 1999, generation: 5, media_type: 'Cartridge', cpu: 'NEC V30 MZ', gpu: 'Custom', memory: '16 KB RAM', best_emulator: 'mednafen_wswan', cores: ['mednafen_wswan'], extensions: ['.ws', '.wsc'], color: '#4682B4', icon: '🎮' },
  { id: 'vectrex', name: 'Vectrex', short_name: 'Vectrex', manufacturer: 'GCE', release_year: 1982, generation: 2, media_type: 'Cartridge', cpu: 'Motorola 6809', gpu: 'Vetorial', memory: '1 KB RAM', best_emulator: 'vecx', cores: ['vecx'], extensions: ['.vec'], color: '#2F4F4F', icon: '🎮' },
];

export function getPlatformInfo(platformId: string): PlatformInfo | undefined {
  return PLATFORMS.find(p => p.id === platformId);
}

export function getPlatformColor(platformId: string): string {
  return getPlatformInfo(platformId)?.color || '#686880';
}

export function getPlatformIcon(platformId: string): string {
  return getPlatformInfo(platformId)?.icon || '🎮';
}