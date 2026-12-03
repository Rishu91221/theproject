import { create } from 'zustand';

interface UiState {
  sidebarOpen: boolean;
  theme: 'dark' | 'light';
  filters: {
    deviceStatus: string;
    taskState: string;
    searchQuery: string;
  };
  toggleSidebar: () => void;
  setTheme: (theme: 'dark' | 'light') => void;
  setDeviceFilter: (status: string) => void;
  setTaskFilter: (state: string) => void;
  setSearch: (query: string) => void;
}

export const useUiStore = create<UiState>((set) => ({
  sidebarOpen: true,
  theme: 'dark',
  filters: {
    deviceStatus: 'all',
    taskState: 'all',
    searchQuery: '',
  },
  toggleSidebar: () => set((s) => ({ sidebarOpen: !s.sidebarOpen })),
  setTheme: (theme) => set({ theme }),
  setDeviceFilter: (deviceStatus) =>
    set((s) => ({ filters: { ...s.filters, deviceStatus } })),
  setTaskFilter: (taskState) =>
    set((s) => ({ filters: { ...s.filters, taskState } })),
  setSearch: (searchQuery) =>
    set((s) => ({ filters: { ...s.filters, searchQuery } })),
}));
