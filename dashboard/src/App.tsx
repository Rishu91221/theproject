import { Routes, Route, Navigate } from 'react-router-dom';
import { useAuthStore } from './store/auth';
import Sidebar from './components/Sidebar';
import Dashboard from './pages/Dashboard';
import Devices from './pages/Devices';
import DeviceDetail from './pages/DeviceDetail';
import Tasks from './pages/Tasks';
import TaskDetail from './pages/TaskDetail';
import Loot from './pages/Loot';
import LootDetail from './pages/LootDetail';
import Audit from './pages/Audit';
import Policies from './pages/Policies';
import Operators from './pages/Operators';
import Deadman from './pages/Deadman';
import Settings from './pages/Settings';
import Login from './pages/Login';

function App() {
  const token = useAuthStore((s) => s.token);

  if (!token) {
    return (
      <Routes>
        <Route path="/login" element={<Login />} />
        <Route path="*" element={<Navigate to="/login" replace />} />
      </Routes>
    );
  }

  return (
    <div className="flex h-screen bg-gray-950 text-gray-100">
      <Sidebar />
      <main className="flex-1 overflow-auto p-6">
        <Routes>
          <Route path="/" element={<Dashboard />} />
          <Route path="/devices" element={<Devices />} />
          <Route path="/devices/:id" element={<DeviceDetail />} />
          <Route path="/tasks" element={<Tasks />} />
          <Route path="/tasks/:id" element={<TaskDetail />} />
          <Route path="/loot" element={<Loot />} />
          <Route path="/loot/:id" element={<LootDetail />} />
          <Route path="/audit" element={<Audit />} />
          <Route path="/policies" element={<Policies />} />
          <Route path="/operators" element={<Operators />} />
          <Route path="/deadman" element={<Deadman />} />
          <Route path="/settings" element={<Settings />} />
          <Route path="*" element={<Navigate to="/" replace />} />
        </Routes>
      </main>
    </div>
  );
}

export default App;
