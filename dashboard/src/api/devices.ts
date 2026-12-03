import { apiClient } from './client';

export interface Device {
  id: string;
  tenant_id: string;
  status: 'active' | 'revoked' | 'stale';
  last_seen?: string;
  model?: string;
  os_version?: string;
}

export interface DeviceListResponse {
  devices: Device[];
  count: number;
}

export const devicesApi = {
  list: (limit = 50, offset = 0) =>
    apiClient.get<DeviceListResponse>(
      `/api/v1/devices?limit=${limit}&offset=${offset}`
    ),

  get: (id: string) => apiClient.get<Device>(`/api/v1/devices/${id}`),

  revoke: (id: string) =>
    apiClient.post<{ status: string; id: string }>(
      `/api/v1/devices/${id}/revoke`
    ),
};
