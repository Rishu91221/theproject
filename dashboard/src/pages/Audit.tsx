import { useQuery } from '@tanstack/react-query';
import { auditApi } from '../api/audit';
import AuditTable from '../components/AuditTable';

export default function Audit() {
  const { data, isLoading } = useQuery({
    queryKey: ['audit'],
    queryFn: () => auditApi.query(200),
  });

  return (
    <div className="space-y-6">
      <h1 className="text-3xl font-bold">Audit Log</h1>

      {isLoading ? (
        <p className="text-gray-400">Loading audit events...</p>
      ) : (
        <AuditTable events={data?.events ?? []} />
      )}
    </div>
  );
}
