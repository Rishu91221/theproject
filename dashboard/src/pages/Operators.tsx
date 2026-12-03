import { useState } from 'react';
import RoleBadge from '../components/RoleBadge';

interface Operator {
  id: string;
  username: string;
  role: 'viewer' | 'operator' | 'admin';
  last_login?: string;
}

const MOCK_OPERATORS: Operator[] = [
  { id: '1', username: 'admin', role: 'admin', last_login: new Date().toISOString() },
  { id: '2', username: 'alice', role: 'operator' },
  { id: '3', username: 'bob', role: 'viewer' },
];

export default function Operators() {
  const [operators] = useState<Operator[]>(MOCK_OPERATORS);

  return (
    <div className="space-y-6">
      <div className="flex justify-between items-center">
        <h1 className="text-3xl font-bold">Operators</h1>
        <button className="px-4 py-2 bg-blue-600 hover:bg-blue-700 rounded">
          + Add Operator
        </button>
      </div>

      <div className="bg-gray-900 rounded-lg overflow-hidden">
        <table className="w-full">
          <thead className="bg-gray-800">
            <tr>
              <th className="px-4 py-3 text-left">Username</th>
              <th className="px-4 py-3 text-left">Role</th>
              <th className="px-4 py-3 text-left">Last Login</th>
              <th className="px-4 py-3 text-right">Actions</th>
            </tr>
          </thead>
          <tbody>
            {operators.map((op) => (
              <tr key={op.id} className="border-t border-gray-800">
                <td className="px-4 py-3 font-mono">{op.username}</td>
                <td className="px-4 py-3">
                  <RoleBadge role={op.role} />
                </td>
                <td className="px-4 py-3 text-sm text-gray-400">
                  {op.last_login
                    ? new Date(op.last_login).toLocaleString()
                    : 'Never'}
                </td>
                <td className="px-4 py-3 text-right">
                  <button className="text-red-400 hover:text-red-300 text-sm">
                    Remove
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
