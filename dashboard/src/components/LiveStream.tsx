import { useEffect, useRef, useState } from 'react';
import { streamClient, type StreamEvent } from '../api/stream';
import { useAuthStore } from '../store/auth';

interface Props {
  deviceId: string;
  streamType: 'camera' | 'screen';
}

export default function LiveStream({ deviceId, streamType }: Props) {
  const [frames, setFrames] = useState<string | null>(null);
  const [connected, setConnected] = useState(false);
  const token = useAuthStore((s) => s.token);
  const videoRef = useRef<HTMLImageElement>(null);

  useEffect(() => {
    if (!token) return;

    streamClient.connect(deviceId, token);
    setConnected(true);

    const unsub = streamClient.subscribe((event: StreamEvent) => {
      if (event.type === streamType) {
        setFrames(`data:image/jpeg;base64,${event.data}`);
      }
    });

    return () => {
      unsub();
      streamClient.disconnect();
      setConnected(false);
    };
  }, [deviceId, streamType, token]);

  return (
    <div className="space-y-2">
      <div className="flex items-center gap-2">
        <span
          className={`w-2 h-2 rounded-full ${
            connected ? 'bg-green-500' : 'bg-red-500'
          }`}
        />
        <span className="text-sm text-gray-400">
          {connected ? 'Live' : 'Disconnected'}
        </span>
      </div>
      <div className="bg-black rounded-lg overflow-hidden aspect-video">
        {frames ? (
          <img
            ref={videoRef}
            src={frames}
            alt="Live stream"
            className="w-full h-full object-contain"
          />
        ) : (
          <div className="w-full h-full flex items-center justify-center text-gray-500">
            Waiting for frames...
          </div>
        )}
      </div>
    </div>
  );
}
