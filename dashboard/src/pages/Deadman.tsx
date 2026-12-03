import { useState } from 'react';

export default function Deadman() {
  const [armed, setArmed] = useState(false);
  const [lastHeartbeat] = useState<Date>(new Date());

  return (
    <div className="space-y-6">
      <h1 className="text-3xl font-bold">Deadman Switch</h1>

      <div className="bg-gray-900 rounded-lg p-6">
        <div className="flex items-center justify-between mb-6">
          <div>
            <h2 className="text-xl font-semibold">Status</h2>
            <p className="text-gray-400 text-sm mt-1">
              {armed
                ? 'Armed — 3/5 shares received'
                : 'Disarmed — no shares received'}
            </p>
          </div>
          <span
            className={`px-4 py-2 rounded font-semibold ${
              armed
                ? 'bg-red-600'
                : 'bg-gray-700'
            }`}
          >
            {armed ? '🔴 ARMED' : '⚪ DISARMED'}
          </span>
        </div>

        <div className="space-y-3">
          <InfoRow
            label="Last Heartbeat"
            value={lastHeartbeat.toLocaleString()}
          />
          <InfoRow label="Timeout" value="12 hours" />
          <InfoRow label="Threshold" value="3 of 5 shares" />
        </div>

        <div className="flex gap-3 mt-6">
          <button
            onClick={() => setArmed(true)}
            disabled={armed}
            className="px-4 py-2 bg-red-600 hover:bg-red-700 rounded disabled:opacity-50"
          >
            Arm Switch
          </button>
          <button
            onClick={() => setArmed(false)}
            disabled={!armed}
            className="px-4 py-2 bg-green-600 hover:bg-green-700 rounded disabled:opacity-50"
          >
            Disarm
          </button>
        </div>
      </div>

      <div className="bg-gray-900 rounded-lg p-6">
        <h2 className="text-xl font-semibold mb-4">Share Holders</h2>
        <div className="space-y-2">
          {[1, 2, 3, 4, 5].map((n) => (
            <div
              key={n}
              className="flex justify-between items-center py-2 border-b border-gray-800"
            >
              <span>Operator #{n}</span>
              <span className="text-green-400 text-sm">✓ Active</span>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}

function InfoRow({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex justify-between border-b border-gray-800 py-2">
      <span className="text-gray-400">{label}</span>
      <span>{value}</span>
    </div>
  );
}
