import { useParams } from 'react-router-dom';
import { useQuery, useMutation } from '@tanstack/react-query';
import { lootApi } from '../api/loot';

export default function LootDetail() {
  const { id } = useParams<{ id: string }>();

  const { data: loot, isLoading } = useQuery({
    queryKey: ['loot', id],
    queryFn: () => lootApi.get(id!),
    enabled: !!id,
  });

  const decryptMutation = useMutation({
    mutationFn: () => lootApi.decrypt(id!),
  });

  if (isLoading) return <p className="text-gray-400">Loading loot...</p>;
  if (!loot) return <p className="text-red-400">Loot not found</p>;

  return (
    <div className="space-y-6">
      <h1 className="text-3xl font-bold">Loot Detail</h1>

      <div className="bg-gray-900 rounded-lg p-6 space-y-3">
        <InfoRow label="ID" value={loot.id} mono />
        <InfoRow label="Type" value={loot.type} />
        <InfoRow label="Size" value={formatBytes(loot.size)} />
        <InfoRow label="SHA-256" value={loot.sha256 ?? 'Unknown'} mono />
        <InfoRow
          label="Device"
          value={loot.device_id ?? 'Unknown'}
          mono
        />
        <InfoRow
          label="Created"
          value={
            loot.created_at
              ? new Date(loot.created_at).toLocaleString()
              : 'Unknown'
          }
        />
      </div>

      <div className="bg-gray-900 rounded-lg p-6">
        <h2 className="text-xl font-semibold mb-4">Actions</h2>
        <div className="flex gap-3">
          <button
            onClick={() => decryptMutation.mutate()}
            disabled={decryptMutation.isPending}
            className="px-4 py-2 bg-yellow-600 hover:bg-yellow-700 rounded disabled:opacity-50"
          >
            {decryptMutation.isPending ? 'Decrypting...' : 'Request Decrypt'}
          </button>
        </div>
        {decryptMutation.data && (
          <p className="mt-3 text-sm text-gray-400">
            {decryptMutation.data.message ?? 'Decryption requested'}
          </p>
        )}
      </div>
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
      <span className={`${mono ? 'font-mono' : ''} text-sm break-all`}>
        {value}
      </span>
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
