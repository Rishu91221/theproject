import { useState } from 'react';
import type { LootItem } from '../api/loot';

interface Props {
  items: LootItem[];
  onSelect?: (item: LootItem) => void;
}

export default function LootBrowser({ items, onSelect }: Props) {
  const [selected, setSelected] = useState<LootItem | null>(null);

  const handleSelect = (item: LootItem) => {
    setSelected(item);
    onSelect?.(item);
  };

  return (
    <div className="grid grid-cols-12 gap-4">
      <div className="col-span-4 bg-gray-900 rounded-lg p-3 max-h-96 overflow-auto">
        <h3 className="text-sm font-semibold mb-2 text-gray-400">
          Files ({items.length})
        </h3>
        <div className="space-y-1">
          {items.map((item) => (
            <button
              key={item.id}
              onClick={() => handleSelect(item)}
              className={`w-full text-left px-2 py-1 rounded text-sm ${
                selected?.id === item.id
                  ? 'bg-blue-600'
                  : 'hover:bg-gray-800'
              }`}
            >
              <div className="font-mono text-xs truncate">{item.id}</div>
              <div className="text-xs text-gray-500">{item.type}</div>
            </button>
          ))}
        </div>
      </div>

      <div className="col-span-8 bg-gray-900 rounded-lg p-4">
        {selected ? (
          <div className="space-y-2">
            <h3 className="font-semibold">{selected.type}</h3>
            <div className="font-mono text-xs text-gray-400">
              ID: {selected.id}
            </div>
            <div className="font-mono text-xs text-gray-400">
              Size: {selected.size} bytes
            </div>
            {selected.sha256 && (
              <div className="font-mono text-xs text-gray-400 break-all">
                SHA256: {selected.sha256}
              </div>
            )}
          </div>
        ) : (
          <div className="text-gray-500 text-sm">
            Select a file to view details.
          </div>
        )}
      </div>
    </div>
  );
}
