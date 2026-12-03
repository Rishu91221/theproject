import { useQuery } from '@tanstack/react-query';
import { devicesApi } from '../api/devices';
import { tasksApi } from '../api/tasks';
import { lootApi } from '../api/loot';
import DeviceMap from '../components/DeviceMap';
import StatCard from '../components/StatCard';

export default function Dashboard() {
  const { data: devices } = useQuery({
    queryKey: ['devices'],
    queryFn: () => devicesApi.list(),
  });

  const { data: tasks } = useQuery({
    queryKey: ['tasks'],
    queryFn: () => tasksApi.list(),
  });

  const { data: loot } = useQuery({
    queryKey: ['loot'],
    queryFn: () => lootApi.list(),
  });

  const deviceCount = devices?.count ?? 0;
  const activeDevices =
    devices?.devices.filter((d) => d.status === 'active').length ?? 0;
  const taskCount = tasks?.tasks.length ?? 0;
  const lootSize =
    loot?.loot.reduce((acc, l) => acc + l.size, 0) ?? 0;

  return (
    <div className="space-y-6">
      <h1 className="text-3xl font-bold">Dashboard</h1>

      <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
        <StatCard label="Total Devices" value={deviceCount} color="blue" />
        <StatCard label="Online" value={activeDevices} color="green" />
        <StatCard label="Tasks" value={taskCount} color="purple" />
        <StatCard
          label="Loot Size"
          value={formatBytes(lootSize)}
          color="orange"
        />
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        <div className="bg-gray-900 rounded-lg p-4">
          <h2 className="text-xl font-semibold mb-4">Device Map</h2>
          <DeviceMap devices={devices?.devices ?? []} />
        </div>

        <div className="bg-gray-900 rounded-lg p-4">
          <h2 className="text-xl font-semibold mb-4">Recent Tasks</h2>
          <div className="space-y-2">
            {(tasks?.tasks ?? []).slice(0, 10).map((t) => (
              <div
                key={t.id}
                className="flex justify-between items-center border-b border-gray-800 pb-2"
              >
                <span className="font-mono text-sm">{t.id.slice(0, 8)}</span>
                <span className={`text-sm ${stateColor(t.state)}`}>
                  {t.state}
                </span>
              </div>
            ))}
            {!tasks?.tasks.length && (
              <p className="text-gray-500 text-sm">No tasks yet.</p>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}

function formatBytes(bytes: number): string {
  if (bytes === 0) return '0 B';
  const k = 1024;
  const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return `${(bytes / Math.pow(k, i)).toFixed(1)} ${sizes[i]}`;
}

function stateColor(state: string): string {
  switch (state) {
    case 'completed':
      return 'text-green-400';
    case 'failed':
      return 'text-red-400';
    case 'queued':
    case 'delivered':
      return 'text-yellow-400';
    default:
      return 'text-gray-400';
  }
}
