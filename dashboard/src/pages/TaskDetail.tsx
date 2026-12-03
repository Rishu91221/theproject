import { useParams } from 'react-router-dom';
import { useQuery } from '@tanstack/react-query';
import { tasksApi } from '../api/tasks';

const STATES = [
  'created',
  'queued',
  'delivered',
  'acked',
  'completed',
];

export default function TaskDetail() {
  const { id } = useParams<{ id: string }>();
  const { data: task, isLoading } = useQuery({
    queryKey: ['task', id],
    queryFn: () => tasksApi.get(id!),
    enabled: !!id,
  });

  if (isLoading) return <p className="text-gray-400">Loading task...</p>;
  if (!task) return <p className="text-red-400">Task not found</p>;

  const currentIndex = STATES.indexOf(task.state);

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-3xl font-bold font-mono">{task.id}</h1>
        <p className="text-gray-400 mt-1">
          Device: <span className="font-mono">{task.device_id}</span>
        </p>
      </div>

      <div className="bg-gray-900 rounded-lg p-6">
        <h2 className="text-xl font-semibold mb-6">Timeline</h2>
        <div className="flex items-center">
          {STATES.map((s, i) => (
            <div key={s} className="flex items-center flex-1">
              <div className="flex flex-col items-center">
                <div
                  className={`w-8 h-8 rounded-full flex items-center justify-center ${
                    i <= currentIndex
                      ? 'bg-green-600'
                      : 'bg-gray-700'
                  }`}
                >
                  {i < currentIndex ? '✓' : i + 1}
                </div>
                <span className="text-xs mt-2 capitalize">{s}</span>
              </div>
              {i < STATES.length - 1 && (
                <div
                  className={`flex-1 h-1 mx-1 ${
                    i < currentIndex ? 'bg-green-600' : 'bg-gray-700'
                  }`}
                />
              )}
            </div>
          ))}
        </div>
      </div>

      <div className="bg-gray-900 rounded-lg p-6 space-y-3">
        <h2 className="text-xl font-semibold mb-4">Details</h2>
        <InfoRow label="Task ID" value={task.id} mono />
        <InfoRow label="Device ID" value={task.device_id} mono />
        <InfoRow label="Capability" value={task.capability_id ?? 'N/A'} />
        <InfoRow label="State" value={task.state} />
        <InfoRow label="Attempt" value={String(task.attempt ?? 0)} />
        <InfoRow
          label="Created"
          value={
            task.created_at
              ? new Date(task.created_at).toLocaleString()
              : 'Unknown'
          }
        />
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
      <span className={mono ? 'font-mono' : ''}>{value}</span>
    </div>
  );
}
