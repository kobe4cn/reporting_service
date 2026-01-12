/**
 * 敏感数据分类组件
 * 用于查看、管理和确认敏感数据字段的分类
 */

import { useState, useEffect } from 'react';
import {
  Box,
  SpaceBetween,
  Header,
  Button,
  Table,
  Pagination,
  TextFilter,
  Select,
  Modal,
  FormField,
  Input,
  Textarea,
  Badge,
  StatusIndicator,
  ColumnLayout,
  ProgressBar,
  Alert,
  ButtonDropdown,
  CollectionPreferences,
} from '@cloudscape-design/components';
import type { SelectProps, TableProps } from '@cloudscape-design/components';
import { complianceService } from '@/services/compliance.service';
import type {
  SensitiveDataField,
  SensitiveDataType,
  SensitivityLevel,
  SensitiveDataScanResult,
} from '@/types/compliance';
import {
  ALL_SENSITIVE_DATA_TYPES,
  ALL_SENSITIVITY_LEVELS,
  SENSITIVE_DATA_TYPE_LABELS,
  SENSITIVE_DATA_TYPE_COLORS,
  SENSITIVITY_LEVEL_LABELS,
  SENSITIVITY_LEVEL_COLORS,
} from '@/types/compliance';

interface SensitiveDataClassifierProps {
  onSuccess: (message: string) => void;
  onError: (message: string) => void;
}

export default function SensitiveDataClassifier({
  onSuccess,
  onError,
}: SensitiveDataClassifierProps) {
  // 数据状态
  const [fields, setFields] = useState<SensitiveDataField[]>([]);
  const [loading, setLoading] = useState(true);
  const [totalCount, setTotalCount] = useState(0);

  // 分页和筛选
  const [currentPage, setCurrentPage] = useState(1);
  const [pageSize, setPageSize] = useState(10);
  const [filterText, setFilterText] = useState('');
  const [selectedType, setSelectedType] = useState<SensitiveDataType | null>(null);
  const [selectedLevel, setSelectedLevel] = useState<SensitivityLevel | null>(null);
  const [showUnconfirmedOnly, setShowUnconfirmedOnly] = useState(false);

  // 选中项
  const [selectedItems, setSelectedItems] = useState<SensitiveDataField[]>([]);

  // 编辑弹窗
  const [editModalVisible, setEditModalVisible] = useState(false);
  const [editingField, setEditingField] = useState<SensitiveDataField | null>(null);
  const [editForm, setEditForm] = useState({
    sensitiveType: '' as SensitiveDataType,
    sensitivityLevel: '' as SensitivityLevel,
    notes: '',
  });
  const [saving, setSaving] = useState(false);

  // 扫描状态
  const [scanning, setScanning] = useState(false);
  const [scanResult, setScanResult] = useState<SensitiveDataScanResult | null>(null);

  // 表格列可见性配置
  const [visibleColumns, setVisibleColumns] = useState([
    'datasourceName',
    'tableName',
    'fieldName',
    'sensitiveType',
    'sensitivityLevel',
    'confidence',
    'confirmed',
  ]);

  useEffect(() => {
    loadFields();
  }, [currentPage, pageSize, filterText, selectedType, selectedLevel, showUnconfirmedOnly]);

  /**
   * 加载敏感数据字段列表
   */
  const loadFields = async () => {
    setLoading(true);
    try {
      const result = await complianceService.listSensitiveFields({
        page: currentPage,
        pageSize,
        keyword: filterText || undefined,
        sensitiveType: selectedType || undefined,
        sensitivityLevel: selectedLevel || undefined,
        confirmed: showUnconfirmedOnly ? false : undefined,
      });
      setFields(result.items);
      setTotalCount(result.total);
    } catch (err) {
      onError('加载敏感数据字段失败');
      // 使用模拟数据
      setFields(getMockFields());
      setTotalCount(50);
    } finally {
      setLoading(false);
    }
  };

  /**
   * 打开编辑弹窗
   */
  const handleEdit = (field: SensitiveDataField) => {
    setEditingField(field);
    setEditForm({
      sensitiveType: field.sensitiveType,
      sensitivityLevel: field.sensitivityLevel,
      notes: field.notes || '',
    });
    setEditModalVisible(true);
  };

  /**
   * 保存编辑
   */
  const handleSaveEdit = async () => {
    if (!editingField) return;

    setSaving(true);
    try {
      await complianceService.updateSensitiveField(editingField.id, {
        sensitiveType: editForm.sensitiveType,
        sensitivityLevel: editForm.sensitivityLevel,
        notes: editForm.notes || undefined,
      });
      onSuccess('敏感数据分类已更新');
      setEditModalVisible(false);
      loadFields();
    } catch (err) {
      onError('更新敏感数据分类失败');
    } finally {
      setSaving(false);
    }
  };

  /**
   * 确认分类
   */
  const handleConfirm = async (fieldIds: string[]) => {
    try {
      await complianceService.confirmSensitiveFields(fieldIds);
      onSuccess(`已确认 ${fieldIds.length} 个字段的分类`);
      setSelectedItems([]);
      loadFields();
    } catch (err) {
      onError('确认分类失败');
    }
  };

  /**
   * 启动敏感数据扫描
   */
  const handleStartScan = async () => {
    setScanning(true);
    setScanResult(null);
    try {
      const result = await complianceService.startSensitiveDataScan({
        datasourceId: 'all',
        scanAllTables: true,
        detectPatterns: true,
      });
      setScanResult(result);
      if (result.status === 'completed') {
        onSuccess(`扫描完成，发现 ${result.sensitiveFieldsFound} 个敏感字段`);
        loadFields();
      }
    } catch (err) {
      onError('启动扫描失败');
    } finally {
      setScanning(false);
    }
  };

  /**
   * 敏感数据类型选项
   */
  const typeOptions: SelectProps.Options = [
    { value: '', label: '全部类型' },
    ...ALL_SENSITIVE_DATA_TYPES.map((type) => ({
      value: type,
      label: SENSITIVE_DATA_TYPE_LABELS[type],
    })),
  ];

  /**
   * 敏感级别选项
   */
  const levelOptions: SelectProps.Options = [
    { value: '', label: '全部级别' },
    ...ALL_SENSITIVITY_LEVELS.map((level) => ({
      value: level,
      label: SENSITIVITY_LEVEL_LABELS[level],
    })),
  ];

  /**
   * 表格列定义
   */
  const columnDefinitions: TableProps<SensitiveDataField>['columnDefinitions'] = [
    {
      id: 'datasourceName',
      header: '数据源',
      cell: (item) => item.datasourceName,
      sortingField: 'datasourceName',
    },
    {
      id: 'tableName',
      header: '表名',
      cell: (item) => item.tableName,
      sortingField: 'tableName',
    },
    {
      id: 'fieldName',
      header: '字段名',
      cell: (item) => (
        <SpaceBetween direction="horizontal" size="xs">
          <Box fontWeight="bold">{item.fieldName}</Box>
          <Box color="text-body-secondary">({item.fieldType})</Box>
        </SpaceBetween>
      ),
      sortingField: 'fieldName',
    },
    {
      id: 'sensitiveType',
      header: '敏感类型',
      cell: (item) => (
        <Badge color={getSensitiveTypeBadgeColor(item.sensitiveType)}>
          {SENSITIVE_DATA_TYPE_LABELS[item.sensitiveType]}
        </Badge>
      ),
      sortingField: 'sensitiveType',
    },
    {
      id: 'sensitivityLevel',
      header: '敏感级别',
      cell: (item) => (
        <StatusIndicator type={getSensitivityLevelStatus(item.sensitivityLevel)}>
          {SENSITIVITY_LEVEL_LABELS[item.sensitivityLevel]}
        </StatusIndicator>
      ),
      sortingField: 'sensitivityLevel',
    },
    {
      id: 'confidence',
      header: '置信度',
      cell: (item) => (
        <Box>
          <ProgressBar value={item.confidence} />
          <Box textAlign="center" fontSize="body-s">
            {item.confidence}%
          </Box>
        </Box>
      ),
      sortingField: 'confidence',
    },
    {
      id: 'detectionMethod',
      header: '检测方式',
      cell: (item) => getDetectionMethodLabel(item.detectionMethod),
    },
    {
      id: 'confirmed',
      header: '状态',
      cell: (item) =>
        item.confirmed ? (
          <StatusIndicator type="success">已确认</StatusIndicator>
        ) : (
          <StatusIndicator type="pending">待确认</StatusIndicator>
        ),
      sortingField: 'confirmed',
    },
    {
      id: 'actions',
      header: '操作',
      cell: (item) => (
        <SpaceBetween direction="horizontal" size="xs">
          <Button variant="link" onClick={() => handleEdit(item)}>
            编辑
          </Button>
          {!item.confirmed && (
            <Button variant="link" onClick={() => handleConfirm([item.id])}>
              确认
            </Button>
          )}
        </SpaceBetween>
      ),
    },
  ];

  return (
    <Box padding={{ top: 'l' }}>
      <SpaceBetween size="l">
        {/* 扫描结果提示 */}
        {scanResult && scanResult.status === 'completed' && (
          <Alert type="success" dismissible onDismiss={() => setScanResult(null)}>
            扫描完成！共扫描 {scanResult.tablesScanned} 张表，{scanResult.fieldsScanned} 个字段，
            发现 {scanResult.sensitiveFieldsFound} 个敏感字段。
          </Alert>
        )}

        {/* 表格 */}
        <Table
          loading={loading}
          loadingText="加载中..."
          items={fields}
          columnDefinitions={columnDefinitions}
          visibleColumns={visibleColumns}
          selectionType="multi"
          selectedItems={selectedItems}
          onSelectionChange={({ detail }) => setSelectedItems(detail.selectedItems)}
          trackBy="id"
          empty={
            <Box textAlign="center" padding="xxl">
              <Box padding={{ bottom: 's' }}>
                <b>没有找到敏感数据字段</b>
              </Box>
              <Box color="text-body-secondary">
                尝试调整筛选条件或启动新的扫描
              </Box>
            </Box>
          }
          header={
            <Header
              variant="h2"
              description="查看和管理系统中识别的敏感数据字段"
              counter={`(${totalCount})`}
              actions={
                <SpaceBetween direction="horizontal" size="xs">
                  <Button
                    onClick={() => handleConfirm(selectedItems.map((item) => item.id))}
                    disabled={selectedItems.length === 0 || selectedItems.every((item) => item.confirmed)}
                  >
                    批量确认
                  </Button>
                  <Button
                    variant="primary"
                    onClick={handleStartScan}
                    loading={scanning}
                    iconName="search"
                  >
                    扫描敏感数据
                  </Button>
                </SpaceBetween>
              }
            >
              敏感数据字段
            </Header>
          }
          filter={
            <SpaceBetween direction="horizontal" size="m">
              <TextFilter
                filteringText={filterText}
                filteringPlaceholder="搜索字段名..."
                onChange={({ detail }) => setFilterText(detail.filteringText)}
              />
              <Select
                selectedOption={
                  selectedType
                    ? typeOptions.find((o) => o.value === selectedType) || null
                    : typeOptions[0]
                }
                onChange={({ detail }) =>
                  setSelectedType((detail.selectedOption?.value as SensitiveDataType) || null)
                }
                options={typeOptions}
              />
              <Select
                selectedOption={
                  selectedLevel
                    ? levelOptions.find((o) => o.value === selectedLevel) || null
                    : levelOptions[0]
                }
                onChange={({ detail }) =>
                  setSelectedLevel((detail.selectedOption?.value as SensitivityLevel) || null)
                }
                options={levelOptions}
              />
              <Button
                variant={showUnconfirmedOnly ? 'primary' : 'normal'}
                onClick={() => setShowUnconfirmedOnly(!showUnconfirmedOnly)}
              >
                {showUnconfirmedOnly ? '显示全部' : '仅待确认'}
              </Button>
            </SpaceBetween>
          }
          pagination={
            <Pagination
              currentPageIndex={currentPage}
              pagesCount={Math.ceil(totalCount / pageSize)}
              onChange={({ detail }) => setCurrentPage(detail.currentPageIndex)}
            />
          }
          preferences={
            <CollectionPreferences
              title="显示偏好"
              confirmLabel="确认"
              cancelLabel="取消"
              preferences={{
                pageSize,
                visibleContent: visibleColumns,
              }}
              pageSizePreference={{
                title: '每页条数',
                options: [
                  { value: 10, label: '10' },
                  { value: 20, label: '20' },
                  { value: 50, label: '50' },
                ],
              }}
              visibleContentPreference={{
                title: '显示列',
                options: [
                  {
                    label: '字段信息',
                    options: [
                      { id: 'datasourceName', label: '数据源' },
                      { id: 'tableName', label: '表名' },
                      { id: 'fieldName', label: '字段名' },
                    ],
                  },
                  {
                    label: '分类信息',
                    options: [
                      { id: 'sensitiveType', label: '敏感类型' },
                      { id: 'sensitivityLevel', label: '敏感级别' },
                      { id: 'confidence', label: '置信度' },
                      { id: 'detectionMethod', label: '检测方式' },
                      { id: 'confirmed', label: '状态' },
                    ],
                  },
                ],
              }}
              onConfirm={({ detail }) => {
                setPageSize(detail.pageSize || 10);
                setVisibleColumns([...(detail.visibleContent || [])]);
              }}
            />
          }
        />
      </SpaceBetween>

      {/* 编辑弹窗 */}
      <Modal
        visible={editModalVisible}
        onDismiss={() => setEditModalVisible(false)}
        header="编辑敏感数据分类"
        footer={
          <Box float="right">
            <SpaceBetween direction="horizontal" size="xs">
              <Button variant="link" onClick={() => setEditModalVisible(false)}>
                取消
              </Button>
              <Button variant="primary" onClick={handleSaveEdit} loading={saving}>
                保存
              </Button>
            </SpaceBetween>
          </Box>
        }
      >
        {editingField && (
          <SpaceBetween size="l">
            {/* 字段信息（只读） */}
            <ColumnLayout columns={3}>
              <FormField label="数据源">
                <Box>{editingField.datasourceName}</Box>
              </FormField>
              <FormField label="表名">
                <Box>{editingField.tableName}</Box>
              </FormField>
              <FormField label="字段名">
                <Box>
                  {editingField.fieldName} ({editingField.fieldType})
                </Box>
              </FormField>
            </ColumnLayout>

            {/* 示例数据 */}
            {editingField.sampleData && editingField.sampleData.length > 0 && (
              <FormField label="示例数据（已脱敏）">
                <Box>
                  {editingField.sampleData.map((sample, index) => (
                    <Badge key={index} color="grey">
                      {sample}
                    </Badge>
                  ))}
                </Box>
              </FormField>
            )}

            {/* 敏感类型 */}
            <FormField label="敏感类型" description="选择该字段的敏感数据类型">
              <Select
                selectedOption={
                  typeOptions.find((o) => o.value === editForm.sensitiveType) || null
                }
                onChange={({ detail }) =>
                  setEditForm({
                    ...editForm,
                    sensitiveType: detail.selectedOption?.value as SensitiveDataType,
                  })
                }
                options={ALL_SENSITIVE_DATA_TYPES.map((type) => ({
                  value: type,
                  label: SENSITIVE_DATA_TYPE_LABELS[type],
                }))}
              />
            </FormField>

            {/* 敏感级别 */}
            <FormField label="敏感级别" description="选择该字段的敏感程度">
              <Select
                selectedOption={
                  levelOptions.find((o) => o.value === editForm.sensitivityLevel) || null
                }
                onChange={({ detail }) =>
                  setEditForm({
                    ...editForm,
                    sensitivityLevel: detail.selectedOption?.value as SensitivityLevel,
                  })
                }
                options={ALL_SENSITIVITY_LEVELS.map((level) => ({
                  value: level,
                  label: SENSITIVITY_LEVEL_LABELS[level],
                }))}
              />
            </FormField>

            {/* 备注 */}
            <FormField label="备注" description="添加关于该字段分类的说明">
              <Textarea
                value={editForm.notes}
                onChange={({ detail }) => setEditForm({ ...editForm, notes: detail.value })}
                placeholder="输入备注信息..."
                rows={3}
              />
            </FormField>
          </SpaceBetween>
        )}
      </Modal>
    </Box>
  );
}

/**
 * 获取敏感类型徽章颜色
 */
function getSensitiveTypeBadgeColor(
  type: SensitiveDataType
): 'red' | 'blue' | 'green' | 'grey' {
  switch (type) {
    case 'PII':
    case 'PHI':
      return 'red';
    case 'PCI':
    case 'FINANCIAL':
      return 'blue';
    case 'CONFIDENTIAL':
      return 'grey';
    default:
      return 'grey';
  }
}

/**
 * 获取敏感级别状态指示器类型
 */
function getSensitivityLevelStatus(
  level: SensitivityLevel
): 'success' | 'warning' | 'error' | 'info' {
  switch (level) {
    case 'low':
      return 'success';
    case 'medium':
      return 'info';
    case 'high':
      return 'warning';
    case 'critical':
      return 'error';
    default:
      return 'info';
  }
}

/**
 * 获取检测方式标签
 */
function getDetectionMethodLabel(method: string): string {
  switch (method) {
    case 'auto':
      return '自动检测';
    case 'manual':
      return '手动标记';
    case 'pattern':
      return '模式匹配';
    default:
      return method;
  }
}

/**
 * 生成模拟敏感数据字段
 */
function getMockFields(): SensitiveDataField[] {
  const types: SensitiveDataType[] = ['PII', 'PHI', 'PCI', 'FINANCIAL', 'CONFIDENTIAL'];
  const levels: SensitivityLevel[] = ['low', 'medium', 'high', 'critical'];
  const methods = ['auto', 'manual', 'pattern'] as const;

  const mockData: Array<{
    datasourceName: string;
    tableName: string;
    fieldName: string;
    fieldType: string;
    sensitiveType: SensitiveDataType;
  }> = [
    { datasourceName: 'MySQL 生产库', tableName: 'users', fieldName: 'id_card', fieldType: 'VARCHAR(18)', sensitiveType: 'PII' },
    { datasourceName: 'MySQL 生产库', tableName: 'users', fieldName: 'phone', fieldType: 'VARCHAR(11)', sensitiveType: 'PII' },
    { datasourceName: 'MySQL 生产库', tableName: 'users', fieldName: 'email', fieldType: 'VARCHAR(100)', sensitiveType: 'PII' },
    { datasourceName: 'MySQL 生产库', tableName: 'orders', fieldName: 'credit_card', fieldType: 'VARCHAR(16)', sensitiveType: 'PCI' },
    { datasourceName: 'MySQL 生产库', tableName: 'orders', fieldName: 'cvv', fieldType: 'VARCHAR(3)', sensitiveType: 'PCI' },
    { datasourceName: 'PostgreSQL 分析库', tableName: 'patients', fieldName: 'diagnosis', fieldType: 'TEXT', sensitiveType: 'PHI' },
    { datasourceName: 'PostgreSQL 分析库', tableName: 'patients', fieldName: 'prescription', fieldType: 'TEXT', sensitiveType: 'PHI' },
    { datasourceName: 'PostgreSQL 分析库', tableName: 'transactions', fieldName: 'amount', fieldType: 'DECIMAL(10,2)', sensitiveType: 'FINANCIAL' },
    { datasourceName: 'PostgreSQL 分析库', tableName: 'transactions', fieldName: 'bank_account', fieldType: 'VARCHAR(20)', sensitiveType: 'FINANCIAL' },
    { datasourceName: 'PostgreSQL 分析库', tableName: 'contracts', fieldName: 'terms', fieldType: 'TEXT', sensitiveType: 'CONFIDENTIAL' },
  ];

  return mockData.map((data, index) => ({
    id: `field-${index + 1}`,
    ...data,
    datasourceId: data.datasourceName === 'MySQL 生产库' ? 'ds-mysql-1' : 'ds-pg-1',
    sensitivityLevel: levels[Math.floor(Math.random() * levels.length)],
    confirmed: Math.random() > 0.3,
    confidence: Math.floor(Math.random() * 30) + 70,
    detectionMethod: methods[Math.floor(Math.random() * methods.length)],
    sampleData: ['***1234', '****5678', '**@**.com'],
    tenantId: 'tenant-1',
    createdAt: new Date().toISOString(),
    updatedAt: new Date().toISOString(),
    createdBy: 'system',
  }));
}
