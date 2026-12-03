import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { Link } from 'react-router-dom';
import { devicesApi } from '../api/devices';
import StatusPill from '../components/StatusPill';
import { useUiStore } from '../store/ui';

export default function Devices() {
  const [page, setPage] = useState(0);
  const limit = 50;
  const filters = useUiStore((s) => s.filters);
  const setDeviceFilter = useUiStore((s) => s.setDeviceFilter);

  const { data, isLoading } = useQuery({
    queryKey: ['devices', page],
    queryFn: () => devicesApi.list(limit, page * limit),
  });

  const filteredDevices =
    data?.devices.filter((d) => {
      if (filters.deviceStatus !== 'all' && d.status !== filters.deviceStatus)
        return false;
      if (
        filters.searchQuery &&
        !d.id.toLowerCase().includes(filters.searchQuery.toLowerCase())
      )
        return false;
      return true;
    }) ?? [];

  return (
    <div className="space-y-6">
      <div className="flex justify-between items-center">
        <h1 className="text-3xl font-bold">Devices</h1>
        <input
          type="text"
          placeholder="Search device ID..."
          className="px-4 py-2 bg-gray-800 border border-gray-700 rounded"
          onChange={(e) => useUiStore.getState().setSearch(e.target.value)}
        />
      </div>

      <div className="flex gap-2">
        {['all', 'active', 'revoked', 'stale'].map((status) => (
          <button
            key={status}
            onClick={() => setDeviceFilter(status)}
            className={`px-4 py-2 rounded ${
              filters.deviceStatus === status
                ? 'bg-blue-600'
                : 'bg-gray-800 hover:bg-gray-700'
            }`}
          >
            {status}
          </button>
        ))}
      </div>

      {isLoading ? (
        <p className="text-gray-400">Loading devices...</p>
      ) : (
        <div className="bg-gray-900 rounded-lg overflow-hidden">
          <table className="w-full">
            <thead className="bg-gray-800">
              <tr>
                <th className="px-4 py-3 text-left">ID</th>
                <th className="px-4 py-3 text-left">Status</th>
                <th className="px-4 py-3 text-left">Tenant</th>
                <th className="px-4 py-3 text-left">Last Seen</th>
                <th className="px-4 py-3 text-right">Actions</th>
              </tr>
            </thead>
            <tbody>
              {filteredDevices.map((d) => (
                <tr key={d.id} className="border-t border-gray-800">
                  <td className="px-4 py-3 font-mono text-sm">{d.id}</td>
                  <td className="px-4 py-3">
                    <StatusPill status={d.status} />
                  </td>
                  <td className="px-4 py-3 text-sm">{d.tenant_id}</td>
                  <td className="px-4 py-3 text-sm">
                    {d.last_seen
                      ? new Date(d.last_seen).toLocaleString()
                      : 'Never'}
                  </td>
                  <td className="px-4 py-3 text-right">
                    <Link
                      to={`/devices/${d.id}`}
                      className="text-blue-400 hover:text-blue-300 text-sm"
                    >
                      View →
                    </Link>
                  </td>
                </tr>
              ))}
              {!filteredDevices.length && (
                <tr>
                  <td
                    colSpan={5}
                    className="px-4 py-8 text-center text-gray-500"
                  >
                    No devices found
                  </td>
                </tr>
              )}
            </tbody>
          </table>
        </div>
      )}

      <div className="flex justify-between items-center">
        <button
          onClick={() => setPage((p) => Math.max(0, p - 1))}
          disabled={page === 0}
          className="px-4 py-2 bg-gray-800 rounded disabled:opacity-50"
        >
          ← Previous
        </button>
        <span className="text-gray-400">Page {page + 1}</span>
        <button
          onClick={() => setPage((p) => p + 1)}
          disabled={(data?.devices.length ?? 0) < limit}
          className="px-4 py-2 bg-gray-800 rounded disabled:opacity-50"
        >
          Next →
        </button>
      </div>
    </div>
  );
}
