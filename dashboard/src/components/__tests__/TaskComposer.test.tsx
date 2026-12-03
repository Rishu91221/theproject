import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import TaskComposer from '../TaskComposer';
import * as tasksApi from '../../api/tasks';

function renderWithQuery(ui: React.ReactElement) {
  const qc = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  return render(<QueryClientProvider client={qc}>{ui}</QueryClientProvider>);
}

describe('TaskComposer', () => {
  it('renders form fields', () => {
    renderWithQuery(<TaskComposer />);
    expect(screen.getByLabelText(/device id/i)).toBeInTheDocument();
    expect(screen.getByLabelText(/capability/i)).toBeInTheDocument();
    expect(screen.getByLabelText(/input/i)).toBeInTheDocument();
  });

  it('validates required device ID', async () => {
    renderWithQuery(<TaskComposer />);
    fireEvent.click(screen.getByRole('button', { name: /send task/i }));
    await waitFor(() => {
      expect(screen.getByText(/device id required/i)).toBeInTheDocument();
    });
  });

  it('submits task on valid input', async () => {
    const spy = vi
      .spyOn(tasksApi.tasksApi, 'create')
      .mockResolvedValue({ task_id: 'test-task-id', status: 'queued' });

    renderWithQuery(<TaskComposer />);
    fireEvent.change(screen.getByLabelText(/device id/i), {
      target: { value: 'device-123' },
    });
    fireEvent.change(screen.getByLabelText(/input/i), {
      target: { value: '{"op":"test"}' },
    });
    fireEvent.click(screen.getByRole('button', { name: /send task/i }));

    await waitFor(() => {
      expect(spy).toHaveBeenCalledWith({
        device_id: 'device-123',
        capability_id: expect.any(String),
        input: { op: 'test' },
      });
    });
  });
});
