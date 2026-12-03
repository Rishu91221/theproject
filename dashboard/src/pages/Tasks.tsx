import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { Link } from 'react-router-dom';
import { tasksApi } from '../api/tasks';
import TaskComposer from '../components/TaskComposer';

export default function Tasks() {
  const [showComposer, setShowComposer] = useState(false);
  const { data, isLoading } = useQuery({
    queryKey: ['tasks'],
    queryFn: () => tasksApi.list(100),
  });

  return (
    <div className="space-y-6">
      <div className="flex justify-between items-center">
        <h1 className="text-3xl font-bold">Tasks</h1>
        <button
          onClick={() => setShowComposer((v) => !v)}
          className="px-4 py-2 bg-blue-600 hover:bg-blue-700 rounded"
        >
          {showComposer ? 'Cancel' : '+ New Task'}
        </button>
      </div>

      {showComposer && (
        <div className="bg-gray-900 rounded-lg p-6">
          <h2 className="text-xl font-semibold mb-4">Compose Task</h2>
          <TaskComposer
            onSuccess={() => {
              setShowComposer(false);
            }}
          />
        </div>
      )}

      {isLoading ? (
        <p className="text-gray-400">Loading tasks...</p>
      ) : (
        <div className="bg-gray-900 rounded-lg overflow-hidden">
          <table className="w-full">
            <thead className="bg-gray-800">
              <tr>
                <th className="px-4 py-3 text-left">Task ID</th>
                <th className="px-4 py-3 text-left">Device</th>
                <th className="px-4 py-3 text-left">Capability</th>
                <th className="px-4 py-3 text-left">State</th>
                <th className="px-4 py-3 text-right">Actions</th>
              </tr>
            </thead>
            <tbody>
              {(data?.tasks ?? []).map((t) => (
                <tr key={t.id} className="border-t border-gray-800">
                  <td className="px-4 py-3 font-mono text-sm">
                    {t.id.slice(0, 8)}
                  </td>
                  <td className="px-4 py-3 font-mono text-sm">
                    {t.device_id.slice(0, 12)}
                  </td>
                  <td className="px-4 py-3">{t.capability_id ?? '-'}</td>
                  <td className="px-4 py-3">
                    <StateBadge state={t.state} />
                  </td>
                  <td className="px-4 py-3 text-right">
                    <Link
                      to={`/tasks/${t.id}`}
                      className="text-blue-400 hover:text-blue-300 text-sm"
                    >
                      View →
                    </Link>
                  </td>
                </tr>
              ))}
              {!data?.tasks.length && (
                <tr>
                  <td
                    colSpan={5}
                    className="px-4 py-8 text-center text-gray-500"
                  >
                    No tasks yet
                  </td>
                </tr>
              )}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}

function StateBadge({ state }: { state: string }) {
  const colors: Record<string, string> = {
    created: 'bg-gray-700',
    queued: 'bg-yellow-700',
    delivered: 'bg-blue-700',
    acked: 'bg-indigo-700',
    completed: 'bg-green-700',
    failed: 'bg-red-700',
    cancelled: 'bg-gray-600',
  };
  return (
    <span
      className={`px-2 py-1 rounded text-xs ${
        colors[state] ?? 'bg-gray-700'
      }`}
    >
      {state}
    </span>
  );
}
