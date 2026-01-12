import { useState } from 'react';
import {
  Box,
  Button,
  Header,
  SpaceBetween,
  Table,
  TextFilter,
  Pagination,
  Badge,
  Link,
  ButtonDropdown,
} from '@cloudscape-design/components';

interface Report {
  id: string;
  name: string;
  description: string;
  type: 'adhoc' | 'scheduled' | 'paginated';
  schedule?: string;
  format: 'pdf' | 'excel' | 'csv' | 'html';
  lastRun: string;
  status: 'completed' | 'running' | 'failed' | 'scheduled';
  createdBy: string;
}

// Mock data
const mockReports: Report[] = [
  {
    id: '1',
    name: 'Weekly Sales Report',
    description: 'Weekly summary of sales performance',
    type: 'scheduled',
    schedule: 'Every Monday at 8:00 AM',
    format: 'pdf',
    lastRun: '2024-01-15 08:00',
    status: 'completed',
    createdBy: 'John Doe',
  },
  {
    id: '2',
    name: 'Monthly Revenue Analysis',
    description: 'Detailed revenue breakdown by region',
    type: 'scheduled',
    schedule: '1st of every month',
    format: 'excel',
    lastRun: '2024-01-01 06:00',
    status: 'completed',
    createdBy: 'Jane Smith',
  },
  {
    id: '3',
    name: 'Customer Churn Report',
    description: 'Analysis of customer retention metrics',
    type: 'adhoc',
    format: 'pdf',
    lastRun: '2024-01-14 14:30',
    status: 'completed',
    createdBy: 'Mike Johnson',
  },
  {
    id: '4',
    name: 'Inventory Status',
    description: 'Current inventory levels and alerts',
    type: 'scheduled',
    schedule: 'Daily at 6:00 AM',
    format: 'csv',
    lastRun: '2024-01-15 06:00',
    status: 'failed',
    createdBy: 'Sarah Wilson',
  },
];

export default function ReportListPage() {
  const [reports] = useState<Report[]>(mockReports);
  const [filterText, setFilterText] = useState('');
  const [currentPage, setCurrentPage] = useState(1);

  const filteredReports = reports.filter(
    (r) =>
      r.name.toLowerCase().includes(filterText.toLowerCase()) ||
      r.description.toLowerCase().includes(filterText.toLowerCase())
  );

  const getStatusBadge = (status: Report['status']) => {
    const colors: Record<Report['status'], 'green' | 'blue' | 'red' | 'grey'> = {
      completed: 'green',
      running: 'blue',
      failed: 'red',
      scheduled: 'grey',
    };
    return <Badge color={colors[status]}>{status}</Badge>;
  };

  const getTypeBadge = (type: Report['type']) => {
    const labels: Record<Report['type'], string> = {
      adhoc: 'Ad-hoc',
      scheduled: 'Scheduled',
      paginated: 'Paginated',
    };
    return <Badge>{labels[type]}</Badge>;
  };

  return (
    <SpaceBetween size="l">
      <Header
        variant="h1"
        description="Create and manage automated reports"
        actions={
          <ButtonDropdown
            items={[
              { id: 'adhoc', text: 'Ad-hoc Report' },
              { id: 'scheduled', text: 'Scheduled Report' },
              { id: 'paginated', text: 'Paginated Report' },
            ]}
            variant="primary"
          >
            Create Report
          </ButtonDropdown>
        }
      >
        Reports
      </Header>

      <Table
        columnDefinitions={[
          {
            id: 'name',
            header: 'Name',
            cell: (item) => <Link href={`/reports/${item.id}`}>{item.name}</Link>,
            sortingField: 'name',
          },
          {
            id: 'type',
            header: 'Type',
            cell: (item) => getTypeBadge(item.type),
          },
          {
            id: 'schedule',
            header: 'Schedule',
            cell: (item) => item.schedule || '-',
          },
          {
            id: 'format',
            header: 'Format',
            cell: (item) => item.format.toUpperCase(),
          },
          {
            id: 'status',
            header: 'Status',
            cell: (item) => getStatusBadge(item.status),
          },
          {
            id: 'lastRun',
            header: 'Last Run',
            cell: (item) => item.lastRun,
          },
          {
            id: 'actions',
            header: 'Actions',
            cell: () => (
              <SpaceBetween direction="horizontal" size="xs">
                <Button variant="link">Run Now</Button>
                <Button variant="link">Download</Button>
              </SpaceBetween>
            ),
          },
        ]}
        items={filteredReports}
        filter={
          <TextFilter
            filteringText={filterText}
            filteringPlaceholder="Search reports"
            onChange={({ detail }) => setFilterText(detail.filteringText)}
          />
        }
        pagination={
          <Pagination
            currentPageIndex={currentPage}
            pagesCount={Math.ceil(filteredReports.length / 10)}
            onChange={({ detail }) => setCurrentPage(detail.currentPageIndex)}
          />
        }
        empty={
          <Box textAlign="center" color="inherit" padding="l">
            <SpaceBetween size="m">
              <b>No reports</b>
              <Box color="text-body-secondary">
                Create your first report to get started
              </Box>
              <Button>Create Report</Button>
            </SpaceBetween>
          </Box>
        }
      />
    </SpaceBetween>
  );
}
