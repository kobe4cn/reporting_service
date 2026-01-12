/**
 * 质量评分卡组件
 * 展示数据质量总体评分和各维度得分，支持趋势指示
 */

import { useMemo } from 'react';
import {
  Box,
  Container,
  Header,
  SpaceBetween,
  Grid,
  ProgressBar,
  StatusIndicator,
  Popover,
  Button,
  Icon,
} from '@cloudscape-design/components';
import type {
  QualityScoreOverview,
  DimensionScore,
  QualityRuleType,
  QUALITY_RULE_TYPE_META,
} from '@/types/dataQuality';
import { QUALITY_RULE_TYPE_META as ruleMeta } from '@/types/dataQuality';

export interface QualityScoreCardProps {
  data: QualityScoreOverview | null;
  loading?: boolean;
  onDimensionClick?: (dimension: QualityRuleType) => void;
  onRefresh?: () => void;
  compact?: boolean;
}

/**
 * 根据分数获取状态指示器类型
 */
function getScoreStatus(score: number): 'success' | 'warning' | 'error' {
  if (score >= 90) return 'success';
  if (score >= 70) return 'warning';
  return 'error';
}

/**
 * 根据分数获取颜色
 */
function getScoreColor(score: number): string {
  if (score >= 90) return '#037f0c';
  if (score >= 70) return '#ec7211';
  return '#d13212';
}

/**
 * 趋势图标组件
 */
function TrendIndicator({
  trend,
  changePercent,
}: {
  trend: 'up' | 'down' | 'stable';
  changePercent: number;
}) {
  const config = {
    up: { icon: 'caret-up-filled' as const, color: '#037f0c', label: '上升' },
    down: { icon: 'caret-down-filled' as const, color: '#d13212', label: '下降' },
    stable: { icon: 'status-pending' as const, color: '#5f6b7a', label: '持平' },
  };

  const { icon, color, label } = config[trend];

  return (
    <span style={{ display: 'inline-block' }}>
      <SpaceBetween direction="horizontal" size="xxs">
        <Icon name={icon} variant={trend === 'up' ? 'success' : trend === 'down' ? 'error' : 'subtle'} />
        <Box color={trend === 'stable' ? 'text-body-secondary' : undefined}>
          {trend !== 'stable' && (
            <span style={{ color }}>
              {changePercent > 0 ? '+' : ''}{changePercent.toFixed(1)}%
            </span>
          )}
          {trend === 'stable' && <span style={{ color }}>--</span>}
        </Box>
      </SpaceBetween>
    </span>
  );
}

/**
 * 总体评分组件
 */
function OverallScore({
  score,
  trend,
  changePercent,
}: {
  score: number;
  trend: 'up' | 'down' | 'stable';
  changePercent: number;
}) {
  const scoreColor = getScoreColor(score);

  return (
    <div style={{ textAlign: 'center' }}>
      <Box padding="l">
        <Box fontSize="display-l" fontWeight="bold" color="text-label">
          <span style={{ color: scoreColor, fontSize: '64px' }}>{score}</span>
          <span style={{ fontSize: '24px', color: '#5f6b7a' }}>/100</span>
        </Box>
        <Box margin={{ top: 's' }}>
          <TrendIndicator trend={trend} changePercent={changePercent} />
        </Box>
        <Box color="text-body-secondary" fontSize="body-s" margin={{ top: 'xs' }}>
          综合数据质量评分
        </Box>
      </Box>
    </div>
  );
}

/**
 * 维度评分项组件
 */
function DimensionScoreItem({
  dimension,
  onClick,
}: {
  dimension: DimensionScore;
  onClick?: () => void;
}) {
  const meta = ruleMeta[dimension.dimension];
  const scoreColor = getScoreColor(dimension.score);
  const status = getScoreStatus(dimension.score);

  return (
    <div
      onClick={onClick}
      className={onClick ? 'clickable-dimension' : ''}
      style={{ cursor: onClick ? 'pointer' : 'default' }}
    >
      <Box padding="s">
        <SpaceBetween size="xs">
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
            <SpaceBetween direction="horizontal" size="xs">
              <StatusIndicator type={status}>
                {meta.label}
              </StatusIndicator>
            </SpaceBetween>
            <SpaceBetween direction="horizontal" size="xs">
              <span style={{ fontWeight: 'bold', color: scoreColor }}>
                {dimension.score}
              </span>
              <TrendIndicator trend={dimension.trend} changePercent={dimension.changePercent} />
            </SpaceBetween>
          </div>
          <ProgressBar
            value={dimension.score}
            additionalInfo={`${dimension.passedCount}/${dimension.ruleCount} 规则通过`}
            status={status === 'error' ? 'error' : undefined}
          />
        </SpaceBetween>
      </Box>
    </div>
  );
}

/**
 * 统计摘要组件
 */
function StatsSummary({
  totalRules,
  activeRules,
  passedRules,
  failedRules,
  warningRules,
}: Pick<QualityScoreOverview, 'totalRules' | 'activeRules' | 'passedRules' | 'failedRules' | 'warningRules'>) {
  return (
    <Grid
      gridDefinition={[
        { colspan: { default: 6, xs: 3 } },
        { colspan: { default: 6, xs: 3 } },
        { colspan: { default: 6, xs: 3 } },
        { colspan: { default: 6, xs: 3 } },
      ]}
    >
      <div style={{ textAlign: 'center' }}>
        <Box padding="xs">
          <Box fontSize="heading-l" fontWeight="bold">
            {totalRules}
          </Box>
          <Box color="text-body-secondary" fontSize="body-s">
            总规则数
          </Box>
        </Box>
      </div>
      <div style={{ textAlign: 'center' }}>
        <Box padding="xs">
          <Box fontSize="heading-l" fontWeight="bold" color="text-status-success">
            {passedRules}
          </Box>
          <Box color="text-body-secondary" fontSize="body-s">
            通过
          </Box>
        </Box>
      </div>
      <div style={{ textAlign: 'center' }}>
        <Box padding="xs">
          <Box fontSize="heading-l" fontWeight="bold" color="text-status-warning">
            {warningRules}
          </Box>
          <Box color="text-body-secondary" fontSize="body-s">
            警告
          </Box>
        </Box>
      </div>
      <div style={{ textAlign: 'center' }}>
        <Box padding="xs">
          <Box fontSize="heading-l" fontWeight="bold" color="text-status-error">
            {failedRules}
          </Box>
          <Box color="text-body-secondary" fontSize="body-s">
            失败
          </Box>
        </Box>
      </div>
    </Grid>
  );
}

/**
 * 质量评分卡主组件
 */
export default function QualityScoreCard({
  data,
  loading = false,
  onDimensionClick,
  onRefresh,
  compact = false,
}: QualityScoreCardProps) {
  // 当数据为空时显示占位内容
  const emptyContent = useMemo(
    () => (
      <div style={{ textAlign: 'center' }}>
        <Box padding="xl" color="text-body-secondary">
          <SpaceBetween size="s">
            <Box>暂无质量评分数据</Box>
            {onRefresh && (
              <Button onClick={onRefresh} iconName="refresh">
                刷新
              </Button>
            )}
          </SpaceBetween>
        </Box>
      </div>
    ),
    [onRefresh]
  );

  if (!data && !loading) {
    return (
      <Container header={<Header variant="h2">数据质量评分</Header>}>
        {emptyContent}
      </Container>
    );
  }

  // 紧凑模式
  if (compact && data) {
    return (
      <Container
        header={
          <Header
            variant="h3"
            actions={
              onRefresh && (
                <Button iconName="refresh" variant="icon" onClick={onRefresh} />
              )
            }
          >
            质量评分
          </Header>
        }
      >
        <SpaceBetween size="m">
          <div style={{ textAlign: 'center' }}>
            <Box fontSize="display-l" fontWeight="bold">
              <span style={{ color: getScoreColor(data.overallScore) }}>
                {data.overallScore}
              </span>
              <span style={{ fontSize: '16px', color: '#5f6b7a' }}>/100</span>
            </Box>
            <TrendIndicator trend={data.trend} changePercent={data.changePercent} />
          </div>
          <Grid
            gridDefinition={[
              { colspan: 4 },
              { colspan: 4 },
              { colspan: 4 },
            ]}
          >
            <div style={{ textAlign: 'center' }}>
              <Box color="text-status-success" fontWeight="bold">
                {data.passedRules}
              </Box>
              <Box fontSize="body-s" color="text-body-secondary">
                通过
              </Box>
            </div>
            <div style={{ textAlign: 'center' }}>
              <Box color="text-status-warning" fontWeight="bold">
                {data.warningRules}
              </Box>
              <Box fontSize="body-s" color="text-body-secondary">
                警告
              </Box>
            </div>
            <div style={{ textAlign: 'center' }}>
              <Box color="text-status-error" fontWeight="bold">
                {data.failedRules}
              </Box>
              <Box fontSize="body-s" color="text-body-secondary">
                失败
              </Box>
            </div>
          </Grid>
        </SpaceBetween>
      </Container>
    );
  }

  return (
    <Container
      header={
        <Header
          variant="h2"
          description={data ? `最后更新: ${new Date(data.lastUpdatedAt).toLocaleString('zh-CN')}` : undefined}
          actions={
            onRefresh && (
              <Button iconName="refresh" onClick={onRefresh} loading={loading}>
                刷新
              </Button>
            )
          }
        >
          数据质量评分
        </Header>
      }
    >
      {loading && !data ? (
        <div style={{ textAlign: 'center' }}>
          <Box padding="xl">
            加载中...
          </Box>
        </div>
      ) : data ? (
        <Grid
          gridDefinition={[
            { colspan: { default: 12, s: 4 } },
            { colspan: { default: 12, s: 8 } },
          ]}
        >
          {/* 左侧：总体评分 */}
          <SpaceBetween size="l">
            <OverallScore
              score={data.overallScore}
              trend={data.trend}
              changePercent={data.changePercent}
            />
            <StatsSummary
              totalRules={data.totalRules}
              activeRules={data.activeRules}
              passedRules={data.passedRules}
              failedRules={data.failedRules}
              warningRules={data.warningRules}
            />
          </SpaceBetween>

          {/* 右侧：维度评分 */}
          <Box>
            <Box padding={{ bottom: 's' }}>
              <Header variant="h3">各维度评分</Header>
            </Box>
            <SpaceBetween size="xs">
              {data.dimensionScores.map((dimension) => (
                <DimensionScoreItem
                  key={dimension.dimension}
                  dimension={dimension}
                  onClick={
                    onDimensionClick
                      ? () => onDimensionClick(dimension.dimension)
                      : undefined
                  }
                />
              ))}
            </SpaceBetween>
          </Box>
        </Grid>
      ) : null}
    </Container>
  );
}
