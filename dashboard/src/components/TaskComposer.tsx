import { useForm } from 'react-hook-form';
import { zodResolver } from '@hookform/resolvers/zod';
import { z } from 'zod';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { tasksApi } from '../api/tasks';

const schema = z.object({
  device_id: z.string().min(1, 'Device ID required'),
  capability_id: z.string().min(1, 'Capability required'),
  input: z.string().default('{}'),
});

type FormData = z.infer<typeof schema>;

const CAPABILITIES = [
  'camera_snapshot',
  'camera_stream',
  'mic_stream',
  'screen_stream',
  'sms_dump',
  'contacts_dump',
  'file_list',
  'location',
  'clipboard',
];

interface Props {
  deviceId?: string;
  onSuccess?: () => void;
}

export default function TaskComposer({ deviceId, onSuccess }: Props) {
  const queryClient = useQueryClient();
  const {
    register,
    handleSubmit,
    formState: { errors },
    reset,
  } = useForm<FormData>({
    resolver: zodResolver(schema),
    defaultValues: {
      device_id: deviceId ?? '',
      capability_id: CAPABILITIES[0],
      input: '{}',
    },
  });

  const mutation = useMutation({
    mutationFn: (data: FormData) => {
      let input: Record<string, unknown> = {};
      try {
        input = JSON.parse(data.input);
      } catch {
        throw new Error('Input must be valid JSON');
      }
      return tasksApi.create({
        device_id: data.device_id,
        capability_id: data.capability_id,
        input,
      });
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['tasks'] });
      reset();
      onSuccess?.();
    },
  });

  return (
    <form
      onSubmit={handleSubmit((data) => mutation.mutate(data))}
      className="space-y-4"
    >
      <div>
        <label className="block text-sm mb-1">Device ID</label>
        <input
          {...register('device_id')}
          className="w-full px-3 py-2 bg-gray-800 border border-gray-700 rounded font-mono text-sm"
          placeholder="device-uuid"
        />
        {errors.device_id && (
          <p className="text-red-400 text-xs mt-1">
            {errors.device_id.message}
          </p>
        )}
      </div>

      <div>
        <label className="block text-sm mb-1">Capability</label>
        <select
          {...register('capability_id')}
          className="w-full px-3 py-2 bg-gray-800 border border-gray-700 rounded"
        >
          {CAPABILITIES.map((c) => (
            <option key={c} value={c}>
              {c}
            </option>
          ))}
        </select>
      </div>

      <div>
        <label className="block text-sm mb-1">Input (JSON)</label>
        <textarea
          {...register('input')}
          rows={4}
          className="w-full px-3 py-2 bg-gray-800 border border-gray-700 rounded font-mono text-sm"
          placeholder='{"op": "start"}'
        />
        {errors.input && (
          <p className="text-red-400 text-xs mt-1">
            {errors.input.message}
          </p>
        )}
      </div>

      <button
        type="submit"
        disabled={mutation.isPending}
        className="px-4 py-2 bg-blue-600 hover:bg-blue-700 rounded disabled:opacity-50"
      >
        {mutation.isPending ? 'Sending...' : 'Send Task'}
      </button>

      {mutation.isSuccess && (
        <p className="text-green-400 text-sm">
          ✓ Task queued: {mutation.data.task_id.slice(0, 8)}
        </p>
      )}
      {mutation.isError && (
        <p className="text-red-400 text-sm">
          ✗ {mutation.error.message}
        </p>
      )}
    </form>
  );
}
