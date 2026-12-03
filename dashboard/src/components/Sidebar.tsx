import { NavLink } from 'react-router-dom';
import { useAuthStore } from '../store/auth';

const NAV_ITEMS = [
  { path: '/', label: 'Dashboard', icon: '📊' },
  { path: '/devices', label: 'Devices', icon: '📱' },
  { path: '/tasks', label: 'Tasks', icon: '📋' },
  { path: '/loot', label: 'Loot', icon: '📁' },
  { path: '/audit', label: 'Audit', icon: '📜' },
  { path: '/policies', label: 'Policies', icon: '🔐' },
  { path: '/operators', label: 'Operators', icon: '👥' },
  { path: '/deadman', label: 'Deadman', icon: '☠️' },
  { path: '/settings', label: 'Settings', icon: '⚙️' },
];

export default function Sidebar() {
  const clearAuth = useAuthStore((s) => s.clearAuth);
  const username = useAuthStore((s) => s.username);

  return (
    <aside className="w-64 bg-gray-900 border-r border-gray-800 flex flex-col">
      <div className="p-6 border-b border-gray-800">
        <h1 className="text-xl font-bold">Operator Console</h1>
        <p className="text-xs text-gray-500 mt-1">v1.0.0</p>
      </div>

      <nav className="flex-1 p-3 space-y-1">
        {NAV_ITEMS.map((item) => (
          <NavLink
            key={item.path}
            to={item.path}
            end={item.path === '/'}
            className={({ isActive }) =>
              `flex items-center gap-3 px-3 py-2 rounded transition ${
                isActive
                  ? 'bg-blue-600 text-white'
                  : 'text-gray-300 hover:bg-gray-800'
              }`
            }
          >
            <span>{item.icon}</span>
            <span>{item.label}</span>
          </NavLink>
        ))}
      </nav>

      <div className="p-4 border-t border-gray-800">
        <div className="text-sm text-gray-400 mb-2">{username}</div>
        <button
          onClick={clearAuth}
          className="w-full px-3 py-2 bg-gray-800 hover:bg-gray-700 rounded text-sm"
        >
          Sign Out
        </button>
      </div>
    </aside>
  );
}
