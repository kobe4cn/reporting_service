/**
 * 数据治理相关类型定义
 * 包含数据目录、血缘关系、元数据等类型
 */

import type { BaseEntity, PageRequest } from './common';

// ============ 资产类型枚举 ============

/**
 * 数据资产类型
 */
export type DataAssetType = 'table' | 'column' | 'dataset' | 'dashboard' | 'report';

/**
 * 数据资产状态
 */
export type DataAssetStatus = 'active' | 'deprecated' | 'draft' | 'archived';

/**
 * 数据分类
 * 用于数据分类分级管理
 */
export type DataClassification = 'public' | 'internal' | 'confidential' | 'restricted';

/**
 * 数据更新频率
 */
export type UpdateFrequency =
  | 'realtime'
  | 'hourly'
  | 'daily'
  | 'weekly'
  | 'monthly'
  | 'quarterly'
  | 'yearly'
  | 'manual';

// ============ 标签相关 ============

/**
 * 数据资产标签
 */
export interface DataAssetTag {
  id: string;
  name: string;
  color: string;
  description?: string;
  category?: string;
}

/**
 * 标签分类
 */
export interface TagCategory {
  id: string;
  name: string;
  description?: string;
  tags: DataAssetTag[];
}

// ============ 元数据相关 ============

/**
 * 数据资产元数据
 */
export interface DataAssetMetadata {
  description: string;
  owner: DataAssetOwner;
  steward?: DataAssetOwner;
  tags: DataAssetTag[];
  classification: DataClassification;
  qualityScore: number;
  updateFrequency: UpdateFrequency;
  lastUpdated: string;
  rowCount?: number;
  sizeBytes?: number;
  customProperties: Record<string, string | number | boolean>;
}

/**
 * 数据资产所有者
 */
export interface DataAssetOwner {
  id: string;
  name: string;
  email: string;
  avatar?: string;
  department?: string;
}

// ============ 列元数据 ============

/**
 * 列数据类型
 */
export type ColumnDataType =
  | 'string'
  | 'integer'
  | 'decimal'
  | 'boolean'
  | 'date'
  | 'datetime'
  | 'timestamp'
  | 'binary'
  | 'array'
  | 'object';

/**
 * 列信息
 */
export interface ColumnInfo {
  id: string;
  name: string;
  displayName: string;
  dataType: ColumnDataType;
  nullable: boolean;
  isPrimaryKey: boolean;
  isForeignKey: boolean;
  description?: string;
  defaultValue?: string;
  sampleValues?: string[];
  statistics?: ColumnStatistics;
}

/**
 * 列统计信息
 */
export interface ColumnStatistics {
  distinctCount: number;
  nullCount: number;
  nullPercentage: number;
  minValue?: string | number;
  maxValue?: string | number;
  avgValue?: number;
  topValues?: Array<{ value: string; count: number }>;
}

// ============ 数据资产 ============

/**
 * 数据资产基础信息
 */
export interface DataAsset extends BaseEntity {
  name: string;
  displayName: string;
  type: DataAssetType;
  status: DataAssetStatus;
  path: string;
  parentId?: string;
  metadata: DataAssetMetadata;
  columns?: ColumnInfo[];
  schemaName?: string;
  tableName?: string;
  datasourceId?: string;
  datasourceName?: string;
}

/**
 * 数据资产摘要（用于列表展示）
 */
export interface DataAssetSummary {
  id: string;
  name: string;
  displayName: string;
  type: DataAssetType;
  status: DataAssetStatus;
  description: string;
  owner: DataAssetOwner;
  tags: DataAssetTag[];
  classification: DataClassification;
  qualityScore: number;
  updateFrequency: UpdateFrequency;
  lastUpdated: string;
  path: string;
  /** 创建时间 */
  createdAt?: string;
  /** 记录数 */
  recordCount?: number;
  /** 列数 */
  columnCount?: number;
}

// ============ 血缘关系 ============

/**
 * 血缘节点类型
 */
export type LineageNodeType = DataAssetType | 'source' | 'transformation' | 'sink';

/**
 * 血缘关系节点
 */
export interface LineageNode {
  id: string;
  name: string;
  type: LineageNodeType;
  assetType?: DataAssetType;
  assetId?: string;
  description?: string;
  metadata?: Record<string, unknown>;
  position?: {
    x: number;
    y: number;
  };
}

/**
 * 血缘关系边
 */
export interface LineageEdge {
  id: string;
  sourceId: string;
  targetId: string;
  transformationType?: string;
  description?: string;
  metadata?: Record<string, unknown>;
}

/**
 * 血缘关系图
 */
export interface LineageGraph {
  nodes: LineageNode[];
  edges: LineageEdge[];
  rootAssetId: string;
  depth: {
    upstream: number;
    downstream: number;
  };
}

/**
 * 血缘查询参数
 */
export interface LineageQueryParams {
  assetId: string;
  direction?: 'upstream' | 'downstream' | 'both';
  depth?: number;
  includeColumns?: boolean;
}

// ============ 目录结构 ============

/**
 * 目录节点类型
 */
export type CatalogNodeType = 'folder' | 'datasource' | 'schema' | 'table' | 'view' | 'dataset' | 'dashboard' | 'report';

/**
 * 目录节点
 */
export interface CatalogNode {
  id: string;
  name: string;
  displayName: string;
  type: CatalogNodeType;
  path: string;
  parentId?: string;
  children?: CatalogNode[];
  hasChildren: boolean;
  isExpanded?: boolean;
  metadata?: {
    description?: string;
    owner?: string;
    itemCount?: number;
    lastUpdated?: string;
  };
}

/**
 * 目录树
 */
export interface CatalogTree {
  roots: CatalogNode[];
  totalCount: number;
}

// ============ 搜索相关 ============

/**
 * 搜索过滤条件
 */
export interface DataAssetSearchFilters {
  types?: DataAssetType[];
  statuses?: DataAssetStatus[];
  classifications?: DataClassification[];
  tagIds?: string[];
  ownerIds?: string[];
  datasourceIds?: string[];
  qualityScoreMin?: number;
  qualityScoreMax?: number;
  updateFrequencies?: UpdateFrequency[];
  createdAfter?: string;
  createdBefore?: string;
  updatedAfter?: string;
  updatedBefore?: string;
}

/**
 * 搜索请求参数
 */
export interface DataAssetSearchParams extends PageRequest {
  keyword?: string;
  filters?: DataAssetSearchFilters;
}

/**
 * 搜索结果高亮
 */
export interface SearchHighlight {
  field: string;
  fragments: string[];
}

/**
 * 搜索结果项
 */
export interface DataAssetSearchResult extends DataAssetSummary {
  score: number;
  highlights?: SearchHighlight[];
}

/**
 * 搜索聚合
 */
export interface SearchAggregation {
  field: string;
  buckets: Array<{
    key: string;
    label: string;
    count: number;
  }>;
}

/**
 * 搜索响应
 */
export interface DataAssetSearchResponse {
  items: DataAssetSearchResult[];
  total: number;
  page: number;
  pageSize: number;
  totalPages: number;
  aggregations?: SearchAggregation[];
  suggestedFilters?: DataAssetSearchFilters;
}

// ============ 数据质量 ============

/**
 * 质量规则类型
 */
export type QualityRuleType =
  | 'completeness'
  | 'uniqueness'
  | 'validity'
  | 'accuracy'
  | 'consistency'
  | 'timeliness';

/**
 * 质量规则
 */
export interface QualityRule {
  id: string;
  name: string;
  type: QualityRuleType;
  description: string;
  expression?: string;
  threshold: number;
  isEnabled: boolean;
}

/**
 * 质量检查结果
 */
export interface QualityCheckResult {
  ruleId: string;
  ruleName: string;
  ruleType: QualityRuleType;
  passed: boolean;
  score: number;
  message?: string;
  checkedAt: string;
  recordsChecked: number;
  recordsPassed: number;
  recordsFailed: number;
}

/**
 * 资产质量报告
 */
export interface AssetQualityReport {
  assetId: string;
  overallScore: number;
  dimensionScores: Record<QualityRuleType, number>;
  ruleResults: QualityCheckResult[];
  lastCheckedAt: string;
  trend: Array<{
    date: string;
    score: number;
  }>;
}

// ============ API 请求/响应类型 ============

/**
 * 创建标签请求
 */
export interface CreateTagRequest {
  name: string;
  color: string;
  description?: string;
  category?: string;
}

/**
 * 更新标签请求
 */
export interface UpdateTagRequest {
  name?: string;
  color?: string;
  description?: string;
  category?: string;
}

/**
 * 更新资产标签请求
 */
export interface UpdateAssetTagsRequest {
  tagIds: string[];
}

/**
 * 更新资产元数据请求
 */
export interface UpdateAssetMetadataRequest {
  description?: string;
  ownerId?: string;
  stewardId?: string;
  classification?: DataClassification;
  updateFrequency?: UpdateFrequency;
  customProperties?: Record<string, string | number | boolean>;
}

/**
 * 资产使用统计
 */
export interface AssetUsageStats {
  assetId: string;
  viewCount: number;
  queryCount: number;
  downloadCount: number;
  uniqueUsers: number;
  lastAccessedAt: string;
  popularQueries?: string[];
  frequentUsers?: DataAssetOwner[];
}

/**
 * 相关资产
 */
export interface RelatedAsset {
  asset: DataAssetSummary;
  relationshipType: 'upstream' | 'downstream' | 'sibling' | 'similar';
  relevanceScore: number;
}
