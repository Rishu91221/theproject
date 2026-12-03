import { useState } from 'react';

export default function Settings() {
  const [apiKey, setApiKey] = useState('');

  return (
    <div className="space-y-6">
      <h1 className="text-3xl font-bold">Settings</h1>

      <div className="bg-gray-900 rounded-lg p-6">
        <h2 className="text-xl font-semibold mb-4">API Keys</h2>
        <div className="space-y-3">
          <input
            type="text"
            value={apiKey}
            onChange={(e) => setApiKey(e.target.value)}
            placeholder="Generated API key will appear here"
            className="w-full px-4 py-2 bg-gray-800 border border-gray-700 rounded font-mono text-sm"
            readOnly
          />
          <button className="px-4 py-2 bg-blue-600 hover:bg-blue-700 rounded">
            Generate New Key
          </button>
        </div>
      </div>

      <div className="bg-gray-900 rounded-lg p-6">
        <h2 className="text-xl font-semibold mb-4">Integrations</h2>
        <div className="space-y-3">
          <Integration name="S3 Storage" status="connected" />
          <Integration name="KMS (HSM)" status="connected" />
          <Integration name="NATS Event Bus" status="connected" />
          <Integration name="PostgreSQL" status="connected" />
        </div>
      </div>
    </div>
  );
}

function Integration({ name, status }: { name: string; status: string }) {
  const colors: Record<string, string> = {
    connected: 'text-green-400',
    disconnected: 'text-red-400',
    error: 'text-yellow-400',
  };
  return (
    <div className="flex justify-between border-b border-gray-800 py-2">
      <span>{name}</span>
      <span className={`text-sm ${colors[status] ?? 'text-gray-400'}`}>
        ● {status}
      </span>
    </div>
  );
}
