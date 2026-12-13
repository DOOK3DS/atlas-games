import { Routes, Route, Navigate } from 'react-router-dom';
import { Suspense, lazy } from 'react';
import { Layout } from '@/components/layout/Layout';
import { GameDetail } from '@/pages/GameDetail';
import { Settings } from '@/pages/Settings';
import { Netplay } from '@/pages/Netplay';
import { LoadingPage } from '@/components/ui/LoadingPage';

const Home = lazy(() => import('@/pages/Home').then(m => ({ default: m.Home })));
const Library = lazy(() => import('@/pages/Library').then(m => ({ default: m.Library })));

function App() {
  return (
    <Suspense fallback={<LoadingPage />}>
      <Routes>
        <Route path="/" element={<Layout />}>
          <Route index element={<Navigate to="/library" replace />} />
          <Route path="home" element={<Home />} />
          <Route path="library" element={<Library />} />
          <Route path="library/:platformId" element={<Library />} />
          <Route path="game/:id" element={<GameDetail />} />
          <Route path="netplay" element={<Netplay />} />
          <Route path="settings" element={<Settings />} />
          <Route path="*" element={<Navigate to="/library" replace />} />
        </Route>
      </Routes>
    </Suspense>
  );
}

export default App;