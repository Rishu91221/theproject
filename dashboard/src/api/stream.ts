export type StreamEvent =
  | { type: 'camera'; data: string; seq: number; timestamp: number }
  | { type: 'mic'; data: string; seq: number; timestamp: number }
  | { type: 'screen'; data: string; seq: number; timestamp: number }
  | { type: 'clipboard'; data: string }
  | { type: 'notification'; data: string };

export class StreamClient {
  private ws: WebSocket | null = null;
  private listeners = new Set<(event: StreamEvent) => void>();

  connect(deviceId: string, token: string) {
    const base = import.meta.env.VITE_WS_BASE || 'ws://localhost:8080';
    const url = `${base}/api/v1/stream?device_id=${deviceId}&token=${token}`;
    this.ws = new WebSocket(url);

    this.ws.onmessage = (msg) => {
      try {
        const event = JSON.parse(msg.data) as StreamEvent;
        this.listeners.forEach((fn) => fn(event));
      } catch {
        // ignore malformed
      }
    };

    this.ws.onclose = () => {
      setTimeout(() => this.connect(deviceId, token), 3000);
    };
  }

  subscribe(fn: (event: StreamEvent) => void) {
    this.listeners.add(fn);
    return () => this.listeners.delete(fn);
  }

  disconnect() {
    this.ws?.close();
    this.ws = null;
    this.listeners.clear();
  }
}

export const streamClient = new StreamClient();
