/**
 * 合规仪表板组件
 * 展示敏感数据统计、脱敏覆盖率、审计事件趋势和合规评分
 */

import { useState, useEffect } from 'react';
import {
  Box,
  SpaceBetween,
  Header,
  Container,
  ColumnLayout,
  PieChart,
  LineChart,
  ProgressBar,
  StatusIndicator,
  Link,
  Spinner,
  Badge,
} from '@cloudscape-design/components';
import { complianceService } from '@/services/compliance.service';
import type { ComplianceDashboardStats } from '@/types/compliance';
import {
  SENSITIVE_DATA_TYPE_LABELS,
  SENSITIVE_DATA_TYPE_COLORS,
  SENSITIVITY_LEVEL_LABELS,
  AUDIT_EVENT_TYPE_LABELS,
} from '@/types/compliance';

interface ComplianceDashboardProps {
  onError: (message: string) => void;
}

export default function ComplianceDashboard({ onError }: ComplianceDashboardProps) {
  const [loading, setLoading] = useState(true);
  const [stats, setStats] = useState<ComplianceDashboardStats | null>(null);

  useEffect(() => {
    loadDashboardStats();
  }, []);

  const loadDashboardStats = async () => {
    setLoading(true);
    try {
      const data = await complianceService.getDashboardStats();
      setStats(data);
    } catch (err) {
      onError('加载合规统计数据失败');
      // 使用模拟数据
      setStats(getMockStats());
    } finally {
      setLoading(false);
    }
  };

  /**
   * 获取合规评分状态指示器类型
   */
  const getScoreStatus = (score: number): 'success' | 'warning' | 'error' => {
    if (score >= 80) return 'success';
    if (score >= 60) return 'warning';
    return 'error';
  };

  /**
   * 获取风险等级标签
   */
  const getRiskLabel = (score: number): string => {
    if (score >= 80) return '低风险';
    if (score >= 60) return '中风险';
    return '高风险';
  };

  if (loading) {
    return (
      <div style={{ textAlign: 'center' }}>
        <Box padding="xxl">
          <Spinner size="large" />
          <Box padding={{ top: 's' }}>加载合规统计数据...</Box>
        </Box>
      </div>
    );
  }

  if (!stats) {
    return (
      <div style={{ textAlign: 'center' }}>
        <Box padding="xxl" color="text-body-secondary">
          无法加载统计数据
        </Box>
      </div>
    );
  }

  // 敏感数据类型分布图数据
  const sensitiveTypePieData = Object.entries(stats.sensitiveData.byType).map(([type, count]) => ({
    title: SENSITIVE_DATA_TYPE_LABELS[type as keyof typeof SENSITIVE_DATA_TYPE_LABELS] || type,
    value: count,
    color: SENSITIVE_DATA_TYPE_COLORS[type as keyof typeof SENSITIVE_DATA_TYPE_COLORS],
  }));

  // 审计事件趋势图数据
  const auditTrendData = stats.audit.trend.map((item) => ({
    x: new Date(item.date),
    y: item.count,
  }));

  // 合规评分趋势图数据
  const scoreTrendData = stats.complianceScore.trend.map((item) => ({
    x: new Date(item.date),
    y: item.score,
  }));

  return (
    <Box padding={{ top: 'l' }}>
      <SpaceBetween size="l">
        {/* 关键指标卡片 */}
        <ColumnLayout columns={4} variant="text-grid">
          <Container>
            <Box variant="awsui-key-label">敏感数据字段</Box>
            <Box variant="awsui-value-large">{stats.sensitiveData.totalFields}</Box>
            <Box color="text-body-secondary">
              {stats.sensitiveData.unconfirmedCount} 个待确认
            </Box>
          </Container>

          <Container>
            <Box variant="awsui-key-label">脱敏规则覆盖率</Box>
            <Box variant="awsui-value-large">
              {stats.masking.coverageRate.toFixed(1)}%
            </Box>
            <ProgressBar
              value={stats.masking.coverageRate}
              variant={stats.masking.coverageRate >= 80 ? 'standalone' : 'key-value'}
            />
          </Container>

          <Container>
            <Box variant="awsui-key-label">近7天审计事件</Box>
            <Box variant="awsui-value-large">{stats.audit.totalEvents}</Box>
            <Box color="text-body-secondary">
              <StatusIndicator type="warning">
                {stats.audit.highRiskEvents} 个高风险事件
              </StatusIndicator>
            </Box>
          </Container>

          <Container>
            <Box variant="awsui-key-label">合规评分</Box>
            <Box variant="awsui-value-large">
              <StatusIndicator type={getScoreStatus(stats.complianceScore.overall)}>
                {stats.complianceScore.overall}
              </StatusIndicator>
            </Box>
            <Box color="text-body-secondary">
              {getRiskLabel(stats.complianceScore.overall)}
            </Box>
          </Container>
        </ColumnLayout>

        {/* 图表区域 */}
        <ColumnLayout columns={2}>
          {/* 敏感数据类型分布 */}
          <Container
            header={
              <Header variant="h3" description="按敏感数据类型统计字段数量">
                敏感数据类型分布
              </Header>
            }
          >
            <PieChart
              data={sensitiveTypePieData}
              detailPopoverContent={(datum, sum) => [
                { key: '数量', value: datum.value },
                { key: '占比', value: `${((datum.value / sum) * 100).toFixed(1)}%` },
              ]}
              segmentDescription={(datum, sum) =>
                `${datum.value} 个字段，占 ${((datum.value / sum) * 100).toFixed(0)}%`
              }
              i18nStrings={{
                detailsValue: '数量',
                detailsPercentage: '占比',
                filterLabel: '按类型筛选',
                filterPlaceholder: '选择类型',
                filterSelectedAriaLabel: '已选择',
                legendAriaLabel: '图例',
                chartAriaRoleDescription: '饼图',
              }}
              ariaLabel="敏感数据类型分布饼图"
              hideFilter
              size="medium"
            />
          </Container>

          {/* 敏感级别分布 */}
          <Container
            header={
              <Header variant="h3" description="按敏感级别统计字段数量">
                敏感级别分布
              </Header>
            }
          >
            <SpaceBetween size="m">
              {Object.entries(stats.sensitiveData.byLevel).map(([level, count]) => (
                <Box key={level}>
                  <SpaceBetween direction="horizontal" size="xs">
                    <div style={{ minWidth: '60px' }}>
                      {SENSITIVITY_LEVEL_LABELS[level as keyof typeof SENSITIVITY_LEVEL_LABELS] || level}
                    </div>
                    <div style={{ minWidth: '40px', textAlign: 'right' }}>
                      <Box variant="awsui-key-label">
                        {count}
                      </Box>
                    </div>
                    <div style={{ flexGrow: 1 }}>
                      <ProgressBar
                        value={(count / stats.sensitiveData.totalFields) * 100}
                        additionalInfo={`${((count / stats.sensitiveData.totalFields) * 100).toFixed(1)}%`}
                      />
                    </div>
                  </SpaceBetween>
                </Box>
              ))}
            </SpaceBetween>
          </Container>
        </ColumnLayout>

        <ColumnLayout columns={2}>
          {/* 审计事件趋势 */}
          <Container
            header={
              <Header variant="h3" description="最近7天的审计事件数量变化">
                审计事件趋势
              </Header>
            }
          >
            <LineChart
              series={[
                {
                  title: '事件数量',
                  type: 'line',
                  data: auditTrendData,
                },
              ]}
              xDomain={[
                auditTrendData[0]?.x || new Date(),
                auditTrendData[auditTrendData.length - 1]?.x || new Date(),
              ]}
              yDomain={[0, Math.max(...auditTrendData.map((d) => d.y)) + 10]}
              i18nStrings={{
                xTickFormatter: (d) =>
                  d.toLocaleDateString('zh-CN', { month: 'short', day: 'numeric' }),
                yTickFormatter: (value) => value.toString(),
              }}
              height={200}
              hideFilter
              hideLegend
            />
          </Container>

          {/* 合规评分趋势 */}
          <Container
            header={
              <Header variant="h3" description="最近7天的合规评分变化">
                合规评分趋势
              </Header>
            }
          >
            <LineChart
              series={[
                {
                  title: '合规评分',
                  type: 'line',
                  data: scoreTrendData,
                },
              ]}
              xDomain={[
                scoreTrendData[0]?.x || new Date(),
                scoreTrendData[scoreTrendData.length - 1]?.x || new Date(),
              ]}
              yDomain={[0, 100]}
              i18nStrings={{
                xTickFormatter: (d) =>
                  d.toLocaleDateString('zh-CN', { month: 'short', day: 'numeric' }),
                yTickFormatter: (value) => value.toString(),
              }}
              height={200}
              hideFilter
              hideLegend
            />
          </Container>
        </ColumnLayout>

        {/* 审计事件类型分布 */}
        <Container
          header={
            <Header variant="h3" description="近7天各类审计事件数量">
              审计事件类型分布
            </Header>
          }
        >
          <ColumnLayout columns={4} variant="text-grid">
            {Object.entries(stats.audit.byEventType).map(([type, count]) => (
              <Box key={type}>
                <Box variant="awsui-key-label">
                  {AUDIT_EVENT_TYPE_LABELS[type as keyof typeof AUDIT_EVENT_TYPE_LABELS] || type}
                </Box>
                <Box variant="awsui-value-large">{count}</Box>
              </Box>
            ))}
          </ColumnLayout>
        </Container>

        {/* 最近告警 */}
        <Container
          header={
            <Header variant="h3" description="需要关注的合规告警">
              最近告警
            </Header>
          }
        >
          {stats.recentAlerts.length > 0 ? (
            <SpaceBetween size="s">
              {stats.recentAlerts.map((alert) => (
                <Box
                  key={alert.id}
                  padding="s"
                  variant="div"
                >
                  <SpaceBetween direction="horizontal" size="xs" alignItems="center">
                    <StatusIndicator
                      type={
                        alert.severity === 'error'
                          ? 'error'
                          : alert.severity === 'warning'
                          ? 'warning'
                          : 'info'
                      }
                    >
                      {alert.message}
                    </StatusIndicator>
                    <Badge color={alert.severity === 'error' ? 'red' : alert.severity === 'warning' ? 'blue' : 'grey'}>
                      {alert.type}
                    </Badge>
                    <Box color="text-body-secondary" fontSize="body-s">
                      {new Date(alert.timestamp).toLocaleString('zh-CN')}
                    </Box>
                  </SpaceBetween>
                </Box>
              ))}
            </SpaceBetween>
          ) : (
            <div style={{ textAlign: 'center' }}>
              <Box padding="l" color="text-body-secondary">
                暂无告警
              </Box>
            </div>
          )}
        </Container>

        {/* 脱敏规则覆盖情况 */}
        <Container
          header={
            <Header
              variant="h3"
              description="敏感数据字段的脱敏规则配置情况"
              actions={
                <Link href="/governance/compliance?tab=masking">
                  查看详情
                </Link>
              }
            >
              脱敏规则覆盖
            </Header>
          }
        >
          <ColumnLayout columns={4} variant="text-grid">
            <Box>
              <Box variant="awsui-key-label">总规则数</Box>
              <Box variant="awsui-value-large">{stats.masking.totalRules}</Box>
            </Box>
            <Box>
              <Box variant="awsui-key-label">启用中</Box>
              <Box variant="awsui-value-large">
                <StatusIndicator type="success">{stats.masking.activeRules}</StatusIndicator>
              </Box>
            </Box>
            <Box>
              <Box variant="awsui-key-label">已覆盖字段</Box>
              <Box variant="awsui-value-large">{stats.masking.coveredFields}</Box>
            </Box>
            <Box>
              <Box variant="awsui-key-label">未覆盖字段</Box>
              <Box variant="awsui-value-large">
                <StatusIndicator type={stats.masking.uncoveredFields > 0 ? 'warning' : 'success'}>
                  {stats.masking.uncoveredFields}
                </StatusIndicator>
              </Box>
            </Box>
          </ColumnLayout>
        </Container>
      </SpaceBetween>
    </Box>
  );
}

/**
 * 生成模拟统计数据
 */
function getMockStats(): ComplianceDashboardStats {
  const now = new Date();
  const trend7Days = Array.from({ length: 7 }, (_, i) => {
    const date = new Date(now);
    date.setDate(date.getDate() - (6 - i));
    return date.toISOString().split('T')[0];
  });

  return {
    sensitiveData: {
      totalFields: 156,
      byType: {
        PII: 45,
        PHI: 28,
        PCI: 32,
        FINANCIAL: 35,
        CONFIDENTIAL: 16,
      },
      byLevel: {
        low: 23,
        medium: 52,
        high: 58,
        critical: 23,
      },
      unconfirmedCount: 12,
    },
    masking: {
      totalRules: 24,
      activeRules: 18,
      coveredFields: 132,
      uncoveredFields: 24,
      coverageRate: 84.6,
    },
    audit: {
      totalEvents: 3456,
      byEventType: {
        DATA_ACCESS: 2890,
        DATA_EXPORT: 234,
        PERMISSION_CHANGE: 156,
        CONFIG_CHANGE: 176,
      },
      highRiskEvents: 23,
      deniedEvents: 45,
      trend: trend7Days.map((date) => ({
        date,
        count: Math.floor(Math.random() * 500) + 300,
      })),
    },
    complianceScore: {
      overall: 78,
      byCategory: {
        '数据分类': 85,
        '脱敏覆盖': 72,
        '访问控制': 80,
        '审计完整性': 75,
      },
      trend: trend7Days.map((date) => ({
        date,
        score: Math.floor(Math.random() * 10) + 73,
      })),
    },
    recentAlerts: [
      {
        id: '1',
        type: '敏感数据',
        message: '发现 5 个新的未分类敏感字段',
        severity: 'warning',
        timestamp: new Date(now.getTime() - 2 * 60 * 60 * 1000).toISOString(),
      },
      {
        id: '2',
        type: '脱敏规则',
        message: '3 个敏感字段缺少脱敏规则配置',
        severity: 'warning',
        timestamp: new Date(now.getTime() - 5 * 60 * 60 * 1000).toISOString(),
      },
      {
        id: '3',
        type: '异常访问',
        message: '检测到异常的大批量数据导出行为',
        severity: 'error',
        timestamp: new Date(now.getTime() - 8 * 60 * 60 * 1000).toISOString(),
      },
    ],
  };
}
