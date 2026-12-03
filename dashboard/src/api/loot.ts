import { apiClient } from './client';

export interface LootItem {
  id: string;
  type: string;
  size: number;
  sha256?: string;
  device_id?: string;
  created_at?: string;
}

export interface LootListResponse {
  loot: LootItem[];
}

export const lootApi = {
  list: (limit = 50) =>
    apiClient.get<LootListResponse>(`/api/v1/loot?limit=${limit}`),

  get: (id: string) => apiClient.get<LootItem>(`/api/v1/loot/${id}`),

  decrypt: (id: string) =>
    apiClient.post<{ id: string; decrypted: boolean; message?: string }>(
      `/api/v1/loot/${id}/decrypt`
    ),
};
