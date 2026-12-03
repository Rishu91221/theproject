import { useState } from 'react';
import type { AuditEvent } from '../api/audit';

interface Props {
  events: AuditEvent[];
}

export default function AuditTable({ events }: Props) {
  const [filter, setFilter] = useState('');

  const filtered = events.filter(
    (e) =>
      !filter ||
      e.actor.toLowerCase().includes(filter.toLowerCase()) ||
      e.action.toLowerCase().includes(filter.toLowerCase())
  );

  return (
    <div className="space-y-3">
      <input
        type="text"
        placeholder="Filter by actor or action..."
        value={filter}
        onChange={(e) => setFilter(e.target.value)}
        className="w-full px-4 py-2 bg-gray-800 border border-gray-700 rounded"
      />
      <div className="bg-gray-900 rounded-lg overflow-hidden">
        <table className="w-full">
          <thead className="bg-gray-800">
            <tr>
              <th className="px-4 py-3 text-left">Timestamp</th>
              <th className="px-4 py-3 text-left">Actor</th>
              <th className="px-4 py-3 text-left">Action</th>
              <th className="px-4 py-3 text-left">Target</th>
            </tr>
          </thead>
          <tbody>
            {filtered.map((e) => (
              <tr key={e.id} className="border-t border-gray-800">
                <td className="px-4 py-2 text-xs text-gray-400 font-mono">
                  {e.timestamp
                    ? new Date(e.timestamp).toLocaleString()
                    : '-'}
                </td>
                <td className="px-4 py-2 font-mono text-sm">{e.actor}</td>
                <td className="px-4 py-2">
                  <span className="px-2 py-1 bg-blue-900 rounded text-xs">
                    {e.action}
                  </span>
                </td>
                <td className="px-4 py-2 text-sm text-gray-400">
                  {e.target ?? '-'}
                </td>
              </tr>
            ))}
            {!filtered.length && (
              <tr>
                <td
                  colSpan={4}
                  className="px-4 py-8 text-center text-gray-500"
                >
                  No audit events
                </td>
              </tr>
            )}
          </tbody>
        </table>
      </div>
    </div>
  );
}
