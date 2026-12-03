import { useQuery } from '@tanstack/react-query';
import { Link } from 'react-router-dom';
import { lootApi } from '../api/loot';

export default function Loot() {
  const { data, isLoading } = useQuery({
    queryKey: ['loot'],
    queryFn: () => lootApi.list(100),
  });

  return (
    <div className="space-y-6">
      <h1 className="text-3xl font-bold">Loot</h1>

      {isLoading ? (
        <p className="text-gray-400">Loading loot...</p>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
          {(data?.loot ?? []).map((item) => (
            <Link
              key={item.id}
              to={`/loot/${item.id}`}
              className="bg-gray-900 rounded-lg p-4 hover:bg-gray-800 transition"
            >
              <div className="flex items-start justify-between mb-2">
                <span className="text-lg font-semibold">{item.type}</span>
                <span className="text-xs bg-gray-800 px-2 py-1 rounded">
                  {formatBytes(item.size)}
                </span>
              </div>
              <p className="font-mono text-xs text-gray-500">
                {item.id.slice(0, 16)}...
              </p>
              {item.device_id && (
                <p className="text-xs text-gray-500 mt-1">
                  From: {item.device_id.slice(0, 12)}
                </p>
              )}
            </Link>
          ))}
          {!data?.loot.length && (
            <p className="text-gray-500 col-span-full">
              No loot collected yet.
            </p>
          )}
        </div>
      )}
    </div>
  );
}

function formatBytes(bytes: number): string {
  if (bytes === 0) return '0 B';
  const k = 1024;
  const sizes = ['B', 'KB', 'MB', 'GB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return `${(bytes / Math.pow(k, i)).toFixed(1)} ${sizes[i]}`;
}
