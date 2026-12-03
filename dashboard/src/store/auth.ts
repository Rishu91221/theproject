import { create } from 'zustand';
import { persist } from 'zustand/middleware';

interface AuthState {
  token: string | null;
  username: string | null;
  role: 'viewer' | 'operator' | 'admin' | null;
  expiresAt: number | null;
  setAuth: (
    token: string,
    username: string,
    role: 'viewer' | 'operator' | 'admin',
    expiresIn: number
  ) => void;
  clearAuth: () => void;
  isExpired: () => boolean;
}

export const useAuthStore = create<AuthState>()(
  persist(
    (set, get) => ({
      token: null,
      username: null,
      role: null,
      expiresAt: null,

      setAuth: (token, username, role, expiresIn) =>
        set({
          token,
          username,
          role,
          expiresAt: Date.now() + expiresIn * 1000,
        }),

      clearAuth: () =>
        set({
          token: null,
          username: null,
          role: null,
          expiresAt: null,
        }),

      isExpired: () => {
        const { expiresAt } = get();
        return expiresAt ? Date.now() >= expiresAt : true;
      },
    }),
    { name: 'operator-auth' }
  )
);
