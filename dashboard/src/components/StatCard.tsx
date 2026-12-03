interface Props {
  label: string;
  value: string | number;
  color: 'blue' | 'green' | 'purple' | 'orange';
}

const COLORS = {
  blue: 'from-blue-600 to-blue-800',
  green: 'from-green-600 to-green-800',
  purple: 'from-purple-600 to-purple-800',
  orange: 'from-orange-600 to-orange-800',
};

export default function StatCard({ label, value, color }: Props) {
  return (
    <div
      className={`bg-gradient-to-br ${COLORS[color]} rounded-lg p-4 shadow-lg`}
    >
      <div className="text-sm opacity-80">{label}</div>
      <div className="text-3xl font-bold mt-1">{value}</div>
    </div>
  );
}
