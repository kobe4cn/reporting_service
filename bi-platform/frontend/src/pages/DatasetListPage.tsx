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
} from '@cloudscape-design/components';

interface Dataset {
  id: string;
  name: string;
  description: string;
  dataSourceName: string;
  dimensionCount: number;
  measureCount: number;
  status: 'ready' | 'building' | 'error';
  lastRefresh: string;
  createdBy: string;
}

// Mock data
const mockDatasets: Dataset[] = [
  {
    id: '1',
    name: 'Sales Analytics',
    description: 'Sales transactions and customer data',
    dataSourceName: 'Production Database',
    dimensionCount: 12,
    measureCount: 8,
    status: 'ready',
    lastRefresh: '2024-01-15 10:00',
    createdBy: 'John Doe',
  },
  {
    id: '2',
    name: 'Marketing Metrics',
    description: 'Campaign performance and lead tracking',
    dataSourceName: 'Analytics Warehouse',
    dimensionCount: 8,
    measureCount: 15,
    status: 'ready',
    lastRefresh: '2024-01-15 09:30',
    createdBy: 'Jane Smith',
  },
  {
    id: '3',
    name: 'Inventory Model',
    description: 'Product inventory and supply chain data',
    dataSourceName: 'Production Database',
    dimensionCount: 6,
    measureCount: 10,
    status: 'building',
    lastRefresh: '2024-01-14 18:00',
    createdBy: 'Mike Johnson',
  },
];

export default function DatasetListPage() {
  const [datasets] = useState<Dataset[]>(mockDatasets);
  const [filterText, setFilterText] = useState('');
  const [currentPage, setCurrentPage] = useState(1);

  const filteredDatasets = datasets.filter(
    (ds) =>
      ds.name.toLowerCase().includes(filterText.toLowerCase()) ||
      ds.description.toLowerCase().includes(filterText.toLowerCase())
  );

  const getStatusBadge = (status: Dataset['status']) => {
    const colors: Record<Dataset['status'], 'green' | 'blue' | 'red'> = {
      ready: 'green',
      building: 'blue',
      error: 'red',
    };
    return <Badge color={colors[status]}>{status}</Badge>;
  };

  return (
    <SpaceBetween size="l">
      <Header
        variant="h1"
        description="Create and manage semantic data models"
        actions={
          <Button variant="primary">Create Dataset</Button>
        }
      >
        Datasets
      </Header>

      <Table
        columnDefinitions={[
          {
            id: 'name',
            header: 'Name',
            cell: (item) => <Link href={`/datasets/${item.id}`}>{item.name}</Link>,
            sortingField: 'name',
          },
          {
            id: 'description',
            header: 'Description',
            cell: (item) => item.description,
          },
          {
            id: 'dataSource',
            header: 'Data Source',
            cell: (item) => item.dataSourceName,
          },
          {
            id: 'fields',
            header: 'Fields',
            cell: (item) => (
              <Box>
                {item.dimensionCount} dimensions, {item.measureCount} measures
              </Box>
            ),
          },
          {
            id: 'status',
            header: 'Status',
            cell: (item) => getStatusBadge(item.status),
          },
          {
            id: 'lastRefresh',
            header: 'Last Refresh',
            cell: (item) => item.lastRefresh,
          },
          {
            id: 'actions',
            header: 'Actions',
            cell: () => (
              <SpaceBetween direction="horizontal" size="xs">
                <Button variant="link">Edit</Button>
                <Button variant="link">Refresh</Button>
              </SpaceBetween>
            ),
          },
        ]}
        items={filteredDatasets}
        filter={
          <TextFilter
            filteringText={filterText}
            filteringPlaceholder="Search datasets"
            onChange={({ detail }) => setFilterText(detail.filteringText)}
          />
        }
        pagination={
          <Pagination
            currentPageIndex={currentPage}
            pagesCount={Math.ceil(filteredDatasets.length / 10)}
            onChange={({ detail }) => setCurrentPage(detail.currentPageIndex)}
          />
        }
        empty={
          <Box textAlign="center" color="inherit" padding="l">
            <SpaceBetween size="m">
              <b>No datasets</b>
              <Box color="text-body-secondary">
                Create your first dataset to start building analytics
              </Box>
              <Button>Create Dataset</Button>
            </SpaceBetween>
          </Box>
        }
      />
    </SpaceBetween>
  );
}
