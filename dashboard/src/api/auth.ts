import { apiClient } from './client';

export interface LoginResponse {
  token: string;
  role: 'viewer' | 'operator' | 'admin';
  expires_in: number;
}

export interface LoginRequest {
  username: string;
  password: string;
  totp_code?: string;
}

export const authApi = {
  login: (req: LoginRequest) =>
    apiClient.post<LoginResponse>('/api/v1/auth/login', req),

  logout: () => apiClient.post<{ status: string }>('/api/v1/auth/logout'),
};
