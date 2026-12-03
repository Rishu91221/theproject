import { apiClient } from './client';

export interface Task {
  id: string;
  device_id: string;
  capability_id?: string;
  state:
    | 'created'
    | 'queued'
    | 'delivered'
    | 'acked'
    | 'completed'
    | 'failed'
    | 'cancelled';
  attempt?: number;
  created_at?: string;
}

export interface CreateTaskRequest {
  device_id: string;
  capability_id: string;
  input: Record<string, unknown>;
}

export interface CreateTaskResponse {
  task_id: string;
  status: string;
}

export const tasksApi = {
  create: (req: CreateTaskRequest) =>
    apiClient.post<CreateTaskResponse>('/api/v1/tasks', req),

  list: (limit = 50) =>
    apiClient.get<{ tasks: Task[] }>(`/api/v1/tasks?limit=${limit}`),

  get: (id: string) => apiClient.get<Task>(`/api/v1/tasks/${id}`),

  cancel: (id: string) =>
    apiClient.post<{ status: string; id: string }>(
      `/api/v1/tasks/${id}/cancel`
    ),
};
