import { Gamepad2 } from 'lucide-react';

export function LoadingPage() {
  return (
    <div className="flex h-full items-center justify-center bg-arena-bg">
      <div className="text-center space-y-6">
        <div className="relative w-24 h-24 mx-auto">
          <div className="absolute inset-0 border-4 border-arena-border rounded-full" />
          <div className="absolute inset-0 border-4 border-arena-accent rounded-full animate-spin border-t-transparent" />
          <Gamepad2 className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-10 h-10 text-arena-accent" />
        </div>
        <div>
          <h2 className="text-2xl font-bold text-arena-text">Arena Console</h2>
          <p className="text-arena-textSecondary mt-1">Carregando...</p>
        </div>
      </div>
    </div>
  );
}

export function LoadingSpinner({ size = 'md', className = '' }: { size?: 'sm' | 'md' | 'lg'; className?: string }) {
  const sizes = {
    sm: 'w-4 h-4 border-2',
    md: 'w-8 h-8 border-3',
    lg: 'w-12 h-12 border-4',
  };
  
  return (
    <div className={`${sizes[size]} border-arena-border border-t-arena-accent rounded-full animate-spin ${className}`} 
         role="status" 
         aria-label="Carregando">
      <span className="sr-only">Carregando...</span>
    </div>
  );
}

export function LoadingSkeleton({ className = '' }: { className?: string }) {
  return (
    <div className={`animate-pulse bg-arena-bgTerritory rounded ${className}`} />
  );
}