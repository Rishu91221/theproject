import { useEffect, useRef } from 'react';
import mapboxgl from 'mapbox-gl';
import type { Device } from '../api/devices';

mapboxgl.accessToken =
  import.meta.env.VITE_MAPBOX_TOKEN ?? 'pk.placeholder';

interface Props {
  devices: Device[];
}

export default function DeviceMap({ devices }: Props) {
  const mapContainer = useRef<HTMLDivElement>(null);
  const map = useRef<mapboxgl.Map | null>(null);

  useEffect(() => {
    if (!mapContainer.current || map.current) return;

    map.current = new mapboxgl.Map({
      container: mapContainer.current,
      style: 'mapbox://styles/mapbox/dark-v11',
      center: [0, 20],
      zoom: 1.5,
    });

    return () => {
      map.current?.remove();
      map.current = null;
    };
  }, []);

  useEffect(() => {
    if (!map.current || devices.length === 0) return;

    const markers: mapboxgl.Marker[] = [];
    devices.forEach((d, idx) => {
      // Use device index to deterministically place marker (no geo data in demo)
      const lng = (idx * 37) % 360 - 180;
      const lat = (idx * 17) % 180 - 90;
      const marker = new mapboxgl.Marker({ color: '#3b82f6' })
        .setLngLat([lng, lat])
        .setPopup(new mapboxgl.Popup().setHTML(`<strong>${d.id}</strong>`))
        .addTo(map.current!);
      markers.push(marker);
    });

    return () => {
      markers.forEach((m) => m.remove());
    };
  }, [devices]);

  return (
    <div
      ref={mapContainer}
      className="w-full h-96 rounded-lg"
      style={{ minHeight: '400px' }}
    />
  );
}
