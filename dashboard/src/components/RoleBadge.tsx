interface Props {
  role: 'viewer' | 'operator' | 'admin';
}

const COLORS: Record<string, string> = {
  viewer: 'bg-gray-700 text-gray-200',
  operator: 'bg-blue-700 text-blue-100',
  admin: 'bg-red-700 text-red-100',
};

export default function RoleBadge({ role }: Props) {
  return (
    <span
      className={`px-2 py-1 rounded text-xs font-semibold uppercase ${
        COLORS[role] ?? COLORS.viewer
      }`}
    >
      {role}
    </span>
  );
}
