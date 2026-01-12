/**
 * 数据目录页面
 * 提供数据资产的浏览、搜索、管理功能
 */

import React, { useState, useEffect, useCallback, useMemo } from 'react';
import {
  AppLayout,
  ContentLayout,
  Header,
  SpaceBetween,
  Container,
  Tabs,
  Button,
  Box,
  BreadcrumbGroup,
  SideNavigation,
  Badge,
  Modal,
  FormField,
  Input,
  Textarea,
  Select,
  Alert,
  Spinner,
  KeyValuePairs,
  ColumnLayout,
  Link,
  StatusIndicator,
  ProgressBar,
} from '@cloudscape-design/components';
import type { SideNavigationProps, SelectProps } from '@cloudscape-design/components';
import DataAssetList from '@/components/governance/DataAssetList';
import DataAssetSearch from '@/components/governance/DataAssetSearch';
import DataAssetCard from '@/components/governance/DataAssetCard';
import DataAssetTags from '@/components/governance/DataAssetTags';
import QualityScoreCard from '@/components/governance/QualityScoreCard';
import SensitiveDataClassifier from '@/components/governance/SensitiveDataClassifier';
import type {
  DataAssetSummary,
  DataAssetSearchFilters,
  DataAssetType,
  DataClassification,
} from '@/types';
import { governanceService } from '@/services/governance.service';

type ViewMode = 'browse' | 'search' | 'detail' | 'lineage';

// 模拟数据资产
const mockAssets: DataAssetSummary[] = [
  {
    id: '1',
    name: 'orders',
    displayName: '订单表',
    type: 'table',
    path: 'sales.orders',
    description: '存储所有客户订单信息，包括订单号、金额、状态等',
    classification: 'internal',
    status: 'active',
    tags: [
      { id: 't1', name: '核心数据', color: '#0972d3' },
      { id: 't2', name: '销售', color: '#037f0c' },
    ],
    owner: { id: 'u1', name: '张三', email: 'zhangsan@example.com', department: '数据团队' },
    qualityScore: 92,
    updateFrequency: 'hourly',
    lastUpdated: new Date().toISOString(),
    createdAt: new Date(Date.now() - 86400000 * 30).toISOString(),
    recordCount: 1500000,
    columnCount: 25,
  },
  {
    id: '2',
    name: 'customers',
    displayName: '客户信息表',
    type: 'table',
    path: 'crm.customers',
    description: '客户基本信息，包含姓名、联系方式、地址等个人数据',
    classification: 'confidential',
    status: 'active',
    tags: [
      { id: 't1', name: '核心数据', color: '#0972d3' },
      { id: 't3', name: 'PII', color: '#d91515' },
    ],
    owner: { id: 'u2', name: '李四', email: 'lisi@example.com', department: '数据团队' },
    qualityScore: 85,
    updateFrequency: 'daily',
    lastUpdated: new Date().toISOString(),
    createdAt: new Date(Date.now() - 86400000 * 60).toISOString(),
    recordCount: 500000,
    columnCount: 32,
  },
  {
    id: '3',
    name: 'products',
    displayName: '产品目录',
    type: 'table',
    path: 'inventory.products',
    description: '产品信息表，包含SKU、名称、价格、库存等',
    classification: 'internal',
    status: 'active',
    tags: [
      { id: 't4', name: '库存', color: '#f59e0b' },
    ],
    owner: { id: 'u1', name: '张三', email: 'zhangsan@example.com', department: '数据团队' },
    qualityScore: 78,
    updateFrequency: 'daily',
    lastUpdated: new Date(Date.now() - 86400000).toISOString(),
    createdAt: new Date(Date.now() - 86400000 * 90).toISOString(),
    recordCount: 50000,
    columnCount: 18,
  },
  {
    id: '4',
    name: 'sales_dashboard',
    displayName: '销售总览仪表板',
    type: 'dashboard',
    path: '/dashboards/sales-overview',
    description: '展示销售核心指标的实时仪表板',
    classification: 'internal',
    status: 'active',
    tags: [
      { id: 't2', name: '销售', color: '#037f0c' },
      { id: 't5', name: '实时', color: '#0972d3' },
    ],
    owner: { id: 'u3', name: '王五', email: 'wangwu@example.com', department: '分析团队' },
    qualityScore: 95,
    updateFrequency: 'realtime',
    lastUpdated: new Date().toISOString(),
    createdAt: new Date(Date.now() - 86400000 * 15).toISOString(),
    recordCount: 0,
    columnCount: 0,
  },
  {
    id: '5',
    name: 'monthly_report',
    displayName: '月度销售报表',
    type: 'report',
    path: '/reports/monthly-sales',
    description: '每月自动生成的销售汇总报表',
    classification: 'internal',
    status: 'active',
    tags: [
      { id: 't2', name: '销售', color: '#037f0c' },
      { id: 't6', name: '定时', color: '#8b5cf6' },
    ],
    owner: { id: 'u3', name: '王五', email: 'wangwu@example.com', department: '分析团队' },
    qualityScore: 88,
    updateFrequency: 'monthly',
    lastUpdated: new Date(Date.now() - 86400000 * 3).toISOString(),
    createdAt: new Date(Date.now() - 86400000 * 120).toISOString(),
    recordCount: 0,
    columnCount: 0,
  },
];

// 模拟标签
const mockTags = [
  { id: 't1', name: '核心数据', color: '#0972d3', description: '关键业务数据' },
  { id: 't2', name: '销售', color: '#037f0c', description: '销售相关数据' },
  { id: 't3', name: 'PII', color: '#d91515', description: '个人身份信息' },
  { id: 't4', name: '库存', color: '#f59e0b', description: '库存相关数据' },
  { id: 't5', name: '实时', color: '#0972d3', description: '实时更新' },
  { id: 't6', name: '定时', color: '#8b5cf6', description: '定时任务' },
];

// 模拟所有者
const mockOwners = [
  { id: 'u1', name: '张三', email: 'zhangsan@example.com', department: '数据团队' },
  { id: 'u2', name: '李四', email: 'lisi@example.com', department: '数据团队' },
  { id: 'u3', name: '王五', email: 'wangwu@example.com', department: '分析团队' },
];

// 分类选项
const CLASSIFICATION_OPTIONS: SelectProps.Option[] = [
  { value: 'public', label: '公开', description: '可公开访问' },
  { value: 'internal', label: '内部', description: '仅内部员工' },
  { value: 'confidential', label: '机密', description: '需要授权访问' },
  { value: 'restricted', label: '限制', description: '严格限制访问' },
];

export default function DataCatalogPage() {
  // 视图状态
  const [viewMode, setViewMode] = useState<ViewMode>('browse');
  const [selectedAsset, setSelectedAsset] = useState<DataAssetSummary | null>(null);

  // 数据状态
  const [assets, setAssets] = useState<DataAssetSummary[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<Error | null>(null);
  const [page, setPage] = useState(1);
  const [total, setTotal] = useState(0);
  const [filterText, setFilterText] = useState('');
  const [searchFilters, setSearchFilters] = useState<DataAssetSearchFilters>({});

  // 侧边栏状态
  const [selectedCategory, setSelectedCategory] = useState<string>('all');

  // 编辑对话框
  const [showEditModal, setShowEditModal] = useState(false);
  const [editingAsset, setEditingAsset] = useState<Partial<DataAssetSummary>>({});
  const [saving, setSaving] = useState(false);

  // 加载数据资产
  const loadAssets = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const response = await governanceService.assets.search({ keyword: filterText, ...searchFilters, page, pageSize: 20 });
      setAssets(response.items);
      setTotal(response.total);
    } catch (err) {
      console.error('加载数据资产失败', err);
      // 使用模拟数据
      let filtered = [...mockAssets];

      // 应用分类筛选
      if (selectedCategory !== 'all') {
        filtered = filtered.filter(a => a.type === selectedCategory);
      }

      // 应用搜索
      if (filterText) {
        const lower = filterText.toLowerCase();
        filtered = filtered.filter(
          a => a.name.toLowerCase().includes(lower) ||
               a.displayName?.toLowerCase().includes(lower) ||
               a.description?.toLowerCase().includes(lower)
        );
      }

      setAssets(filtered);
      setTotal(filtered.length);
    } finally {
      setLoading(false);
    }
  }, [page, searchFilters, selectedCategory, filterText]);

  useEffect(() => {
    loadAssets();
  }, [loadAssets]);

  // 处理搜索
  const handleSearch = useCallback((keyword: string, filters: DataAssetSearchFilters) => {
    setFilterText(keyword);
    setSearchFilters(filters);
    setPage(1);
  }, []);

  // 处理资产点击
  const handleAssetClick = useCallback((asset: DataAssetSummary) => {
    setSelectedAsset(asset);
    setViewMode('detail');
  }, []);

  // 处理编辑
  const handleEdit = useCallback((asset: DataAssetSummary) => {
    setEditingAsset({ ...asset });
    setShowEditModal(true);
  }, []);

  // 保存编辑
  const handleSaveEdit = async () => {
    if (!editingAsset.id) return;
    setSaving(true);
    try {
      // 调用 API 保存
      // await governanceService.updateAsset(editingAsset.id, editingAsset);
      setShowEditModal(false);
      loadAssets();
    } catch (err) {
      console.error('保存失败', err);
    } finally {
      setSaving(false);
    }
  };

  // 侧边导航
  const sideNavItems: SideNavigationProps.Item[] = [
    {
      type: 'section',
      text: '浏览',
      items: [
        { type: 'link', text: '全部资产', href: '#all' },
        { type: 'link', text: '表', href: '#table' },
        { type: 'link', text: '数据集', href: '#dataset' },
        { type: 'link', text: '仪表板', href: '#dashboard' },
        { type: 'link', text: '报表', href: '#report' },
      ],
    },
    {
      type: 'section',
      text: '分类',
      items: [
        { type: 'link', text: '公开数据', href: '#public' },
        { type: 'link', text: '内部数据', href: '#internal' },
        { type: 'link', text: '机密数据', href: '#confidential' },
        { type: 'link', text: '限制数据', href: '#restricted' },
      ],
    },
    {
      type: 'section',
      text: '快捷入口',
      items: [
        { type: 'link', text: '我的资产', href: '#my-assets' },
        { type: 'link', text: '最近访问', href: '#recent' },
        { type: 'link', text: '收藏', href: '#favorites' },
      ],
    },
  ];

  // 统计数据
  const stats = useMemo(() => {
    const tableCount = mockAssets.filter(a => a.type === 'table').length;
    const datasetCount = mockAssets.filter(a => a.type === 'dataset').length;
    const dashboardCount = mockAssets.filter(a => a.type === 'dashboard').length;
    const reportCount = mockAssets.filter(a => a.type === 'report').length;
    const avgQuality = mockAssets.reduce((sum, a) => sum + a.qualityScore, 0) / mockAssets.length;

    return { tableCount, datasetCount, dashboardCount, reportCount, avgQuality, total: mockAssets.length };
  }, []);

  // 渲染资产详情
  const renderAssetDetail = () => {
    if (!selectedAsset) return null;

    const qualityStatus: 'success' | 'error' | 'in-progress' = selectedAsset.qualityScore >= 80 ? 'success' :
                         selectedAsset.qualityScore >= 60 ? 'in-progress' : 'error';

    return (
      <SpaceBetween size="l">
        {/* 基本信息 */}
        <Container
          header={
            <Header
              variant="h2"
              actions={
                <SpaceBetween direction="horizontal" size="xs">
                  <Button onClick={() => handleEdit(selectedAsset)}>编辑</Button>
                  <Button>添加到收藏</Button>
                </SpaceBetween>
              }
            >
              {selectedAsset.displayName || selectedAsset.name}
            </Header>
          }
        >
          <SpaceBetween size="l">
            <KeyValuePairs
              columns={3}
              items={[
                { label: '技术名称', value: selectedAsset.name },
                { label: '类型', value: <Badge color="blue">{selectedAsset.type}</Badge> },
                { label: '路径', value: selectedAsset.path },
                { label: '所有者', value: selectedAsset.owner.name },
                {
                  label: '分类级别',
                  value: (
                    <Badge
                      color={
                        selectedAsset.classification === 'public'
                          ? 'green'
                          : selectedAsset.classification === 'internal'
                          ? 'blue'
                          : 'red'
                      }
                    >
                      {selectedAsset.classification}
                    </Badge>
                  ),
                },
                { label: '状态', value: <StatusIndicator type="success">{selectedAsset.status}</StatusIndicator> },
              ]}
            />

            <Box>
              <Box fontWeight="bold" margin={{ bottom: 'xs' }}>描述</Box>
              <Box color="text-body-secondary">{selectedAsset.description || '暂无描述'}</Box>
            </Box>

            <Box>
              <Box fontWeight="bold" margin={{ bottom: 'xs' }}>标签</Box>
              <SpaceBetween direction="horizontal" size="xs">
                {selectedAsset.tags.map(tag => (
                  <Badge key={tag.id} color="grey">{tag.name}</Badge>
                ))}
              </SpaceBetween>
            </Box>
          </SpaceBetween>
        </Container>

        {/* 质量信息 */}
        <Container header={<Header variant="h2">数据质量</Header>}>
          <ColumnLayout columns={2}>
            <Box>
              <Box fontWeight="bold" margin={{ bottom: 'xs' }}>质量评分</Box>
              <ProgressBar
                value={selectedAsset.qualityScore}
                status={qualityStatus}
                description={`${selectedAsset.qualityScore}%`}
              />
            </Box>
            <KeyValuePairs
              columns={2}
              items={[
                { label: '记录数', value: selectedAsset.recordCount?.toLocaleString() || 'N/A' },
                { label: '字段数', value: selectedAsset.columnCount?.toString() || 'N/A' },
                { label: '最后更新', value: new Date(selectedAsset.lastUpdated).toLocaleString('zh-CN') },
                { label: '创建时间', value: selectedAsset.createdAt ? new Date(selectedAsset.createdAt).toLocaleDateString('zh-CN') : 'N/A' },
              ]}
            />
          </ColumnLayout>
        </Container>

        {/* 相关资产 */}
        <Container header={<Header variant="h2">相关资产</Header>}>
          <Box color="text-body-secondary" textAlign="center" padding="l">
            暂无相关资产信息
          </Box>
        </Container>
      </SpaceBetween>
    );
  };

  // 渲染主内容
  const renderContent = () => {
    if (viewMode === 'detail' && selectedAsset) {
      return renderAssetDetail();
    }

    return (
      <SpaceBetween size="l">
        {/* 统计卡片 */}
        <Container>
          <ColumnLayout columns={5} variant="text-grid">
            <Box>
              <Box fontSize="display-l" fontWeight="bold">{stats.total}</Box>
              <Box color="text-body-secondary">总资产数</Box>
            </Box>
            <Box>
              <Box fontSize="display-l" fontWeight="bold">{stats.tableCount}</Box>
              <Box color="text-body-secondary">表</Box>
            </Box>
            <Box>
              <Box fontSize="display-l" fontWeight="bold">{stats.dashboardCount}</Box>
              <Box color="text-body-secondary">仪表板</Box>
            </Box>
            <Box>
              <Box fontSize="display-l" fontWeight="bold">{stats.reportCount}</Box>
              <Box color="text-body-secondary">报表</Box>
            </Box>
            <Box>
              <Box fontSize="display-l" fontWeight="bold">{stats.avgQuality.toFixed(0)}%</Box>
              <Box color="text-body-secondary">平均质量</Box>
            </Box>
          </ColumnLayout>
        </Container>

        {/* 搜索组件 */}
        <DataAssetSearch
          onSearch={handleSearch}
          onReset={() => {
            setFilterText('');
            setSearchFilters({});
          }}
          tags={mockTags}
          owners={mockOwners}
          loading={loading}
        />

        {/* 资产列表 */}
        <DataAssetList
          assets={assets}
          loading={loading}
          totalCount={total}
          currentPage={page}
          pageSize={20}
          onPageChange={setPage}
          onAssetClick={handleAssetClick}
          filterText={filterText}
          onFilterChange={setFilterText}
        />
      </SpaceBetween>
    );
  };

  return (
    <AppLayout
      contentType="default"
      content={
        <ContentLayout
          header={
            <Header
              variant="h1"
              description="浏览和管理企业数据资产目录"
              actions={
                <SpaceBetween direction="horizontal" size="xs">
                  {viewMode === 'detail' && (
                    <Button onClick={() => setViewMode('browse')}>返回列表</Button>
                  )}
                  <Button variant="primary">注册新资产</Button>
                </SpaceBetween>
              }
            >
              数据目录
            </Header>
          }
        >
          {renderContent()}
        </ContentLayout>
      }
      navigation={
        <SideNavigation
          header={{ text: '数据目录', href: '/governance/catalog' }}
          items={sideNavItems}
          activeHref={`#${selectedCategory}`}
          onFollow={({ detail }) => {
            const category = detail.href.replace('#', '');
            setSelectedCategory(category);
            setPage(1);
          }}
        />
      }
      breadcrumbs={
        <BreadcrumbGroup
          items={[
            { text: '首页', href: '/' },
            { text: '数据治理', href: '/governance' },
            { text: '数据目录', href: '/governance/catalog' },
            ...(viewMode === 'detail' && selectedAsset
              ? [{ text: selectedAsset.displayName || selectedAsset.name, href: '#' }]
              : []),
          ]}
        />
      }
      toolsHide
    />
  );

  return (
    <>
      {/* 主页面内容已在上面 */}

      {/* 编辑对话框 */}
      <Modal
        visible={showEditModal}
        onDismiss={() => setShowEditModal(false)}
        header="编辑资产信息"
        size="large"
        footer={
          <SpaceBetween direction="horizontal" size="xs">
            <Button onClick={() => setShowEditModal(false)}>取消</Button>
            <Button variant="primary" onClick={handleSaveEdit} loading={saving}>
              保存
            </Button>
          </SpaceBetween>
        }
      >
        <SpaceBetween size="l">
          <FormField label="显示名称">
            <Input
              value={editingAsset.displayName || ''}
              onChange={({ detail }) =>
                setEditingAsset({ ...editingAsset, displayName: detail.value })
              }
            />
          </FormField>

          <FormField label="描述">
            <Textarea
              value={editingAsset.description || ''}
              onChange={({ detail }) =>
                setEditingAsset({ ...editingAsset, description: detail.value })
              }
              rows={4}
            />
          </FormField>

          <FormField label="分类级别">
            <Select
              selectedOption={
                CLASSIFICATION_OPTIONS.find(o => o.value === editingAsset.classification) || null
              }
              onChange={({ detail }) =>
                setEditingAsset({
                  ...editingAsset,
                  classification: detail.selectedOption.value as DataClassification,
                })
              }
              options={CLASSIFICATION_OPTIONS}
            />
          </FormField>
        </SpaceBetween>
      </Modal>
    </>
  );
}
