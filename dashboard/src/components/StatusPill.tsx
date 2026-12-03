interface Props {
  status: string;
}

export default function StatusPill({ status }: Props) {
  const colors: Record<string, string> = {
    active: 'bg-green-900 text-green-300',
    online: 'bg-green-900 text-green-300',
    stale: 'bg-yellow-900 text-yellow-300',
    revoked: 'bg-red-900 text-red-300',
    offline: 'bg-gray-700 text-gray-300',
  };

  return (
    <span
      className={`inline-flex items-center gap-1 px-2 py-1 rounded text-xs font-medium ${
        colors[status] ?? colors.offline
      }`}
    >
      <span className="w-1.5 h-1.5 rounded-full bg-current" />
      {status}
    </span>
  );
}
