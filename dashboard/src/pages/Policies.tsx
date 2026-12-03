import { useState } from 'react';

const CAPABILITIES = [
  'camera_stream',
  'mic_stream',
  'screen_stream',
  'sms',
  'contacts',
  'files',
  'location',
  'clipboard',
  'keylog',
];

export default function Policies() {
  const [enabled, setEnabled] = useState<Record<string, boolean>>(
    Object.fromEntries(CAPABILITIES.map((c) => [c, true]))
  );

  const toggle = (cap: string) =>
    setEnabled((prev) => ({ ...prev, [cap]: !prev[cap] }));

  return (
    <div className="space-y-6">
      <h1 className="text-3xl font-bold">Policies</h1>

      <div className="bg-gray-900 rounded-lg p-6">
        <h2 className="text-xl font-semibold mb-4">
          Allowed Capabilities
        </h2>
        <div className="space-y-2">
          {CAPABILITIES.map((cap) => (
            <div
              key={cap}
              className="flex items-center justify-between border-b border-gray-800 py-3"
            >
              <span className="font-mono text-sm">{cap}</span>
              <button
                onClick={() => toggle(cap)}
                className={`w-12 h-6 rounded-full transition ${
                  enabled[cap] ? 'bg-green-600' : 'bg-gray-700'
                } relative`}
              >
                <span
                  className={`absolute top-0.5 w-5 h-5 bg-white rounded-full transition ${
                    enabled[cap] ? 'left-6' : 'left-0.5'
                  }`}
                />
              </button>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
