import { useState } from 'react';
import { useParams } from 'react-router-dom';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { devicesApi } from '../api/devices';
import StatusPill from '../components/StatusPill';
import TaskComposer from '../components/TaskComposer';

export default function DeviceDetail() {
  const { id } = useParams<{ id: string }>();
  const [tab, setTab] = useState<'identity' | 'tasks' | 'loot'>('identity');
  const queryClient = useQueryClient();

  const { data: device, isLoading } = useQuery({
    queryKey: ['device', id],
    queryFn: () => devicesApi.get(id!),
    enabled: !!id,
  });

  const revokeMutation = useMutation({
    mutationFn: () => devicesApi.revoke(id!),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['device', id] });
      queryClient.invalidateQueries({ queryKey: ['devices'] });
    },
  });

  if (isLoading) return <p className="text-gray-400">Loading device...</p>;
  if (!device) return <p className="text-red-400">Device not found</p>;

  return (
    <div className="space-y-6">
      <div className="flex justify-between items-start">
        <div>
          <h1 className="text-3xl font-bold font-mono">{device.id}</h1>
          <div className="mt-2 flex items-center gap-3">
            <StatusPill status={device.status} />
            <span className="text-sm text-gray-400">
              Tenant: {device.tenant_id}
            </span>
          </div>
        </div>
        <div className="flex gap-2">
          <button
            onClick={() => revokeMutation.mutate()}
            disabled={device.status === 'revoked'}
            className="px-4 py-2 bg-red-600 hover:bg-red-700 rounded disabled:opacity-50"
          >
            Revoke Device
          </button>
        </div>
      </div>

      <div className="flex border-b border-gray-800">
        {(['identity', 'tasks', 'loot'] as const).map((t) => (
          <button
            key={t}
            onClick={() => setTab(t)}
            className={`px-6 py-3 capitalize ${
              tab === t
                ? 'border-b-2 border-blue-500 text-white'
                : 'text-gray-400'
            }`}
          >
            {t}
          </button>
        ))}
      </div>

      {tab === 'identity' && (
        <div className="bg-gray-900 rounded-lg p-6 space-y-3">
          <h2 className="text-xl font-semibold mb-4">Identity</h2>
          <InfoRow label="Device ID" value={device.id} mono />
          <InfoRow label="Tenant" value={device.tenant_id} />
          <InfoRow label="Status" value={device.status} />
          <InfoRow
            label="Model"
            value={device.model ?? 'Unknown'}
          />
          <InfoRow
            label="OS Version"
            value={device.os_version ?? 'Unknown'}
          />
          <InfoRow
            label="Last Seen"
            value={
              device.last_seen
                ? new Date(device.last_seen).toLocaleString()
                : 'Never'
            }
          />
        </div>
      )}

      {tab === 'tasks' && (
        <div className="bg-gray-900 rounded-lg p-6">
          <h2 className="text-xl font-semibold mb-4">Send Command</h2>
          <TaskComposer deviceId={device.id} />
        </div>
      )}

      {tab === 'loot' && (
        <div className="bg-gray-900 rounded-lg p-6">
          <h2 className="text-xl font-semibold mb-4">Collected Loot</h2>
          <p className="text-gray-400">Loot list for this device (coming from /api/v1/loot?device_id={device.id})</p>
        </div>
      )}
    </div>
  );
}

function InfoRow({
  label,
  value,
  mono,
}: {
  label: string;
  value: string;
  mono?: boolean;
}) {
  return (
    <div className="flex justify-between border-b border-gray-800 py-2">
      <span className="text-gray-400">{label}</span>
      <span className={mono ? 'font-mono' : ''}>{value}</span>
    </div>
  );
}
