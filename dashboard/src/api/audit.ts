import { apiClient } from './client';

export interface AuditEvent {
  id: string;
  actor: string;
  action: string;
  target?: string;
  timestamp?: string;
}

export interface AuditListResponse {
  events: AuditEvent[];
}

export const auditApi = {
  query: (limit = 100) =>
    apiClient.get<AuditListResponse>(`/api/v1/audit?limit=${limit}`),

  verify: (anchorId: string) =>
    apiClient.get<{ anchor_id: string; valid: boolean }>(
      `/api/v1/audit/verify?anchor_id=${anchorId}`
    ),
};
