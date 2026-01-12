/**
 * 钻取路径组件
 * 显示当前钻取的层级路径，支持点击返回上层
 */

import React, { useCallback } from 'react';
import {
  BreadcrumbGroup,
  Box,
  SpaceBetween,
  Button,
  Icon,
} from '@cloudscape-design/components';
import { useWidgetDrill, DrillLevel } from './DrillDownContext';

export interface DrillDownPathProps {
  widgetId: string;
  rootLabel?: string;
  showResetButton?: boolean;
  compact?: boolean;
  onLevelClick?: (level: number, drillLevel?: DrillLevel) => void;
}

export function DrillDownPath({
  widgetId,
  rootLabel = '全部',
  showResetButton = true,
  compact = false,
  onLevelClick,
}: DrillDownPathProps) {
  const { path, level, canDrillUp, drillUp, reset } = useWidgetDrill(widgetId);

  const handleItemClick = useCallback((index: number) => {
    if (index === 0) {
      // 点击根节点，重置钻取
      reset();
      onLevelClick?.(0);
    } else {
      // 点击中间节点，返回到该层级
      drillUp(index);
      onLevelClick?.(index, path[index - 1]);
    }
  }, [reset, drillUp, path, onLevelClick]);

  // 没有钻取时不显示
  if (level === 0) {
    return null;
  }

  // 构建面包屑项
  const items = [
    { text: rootLabel, href: '#' },
    ...path.map((drill, index) => ({
      text: `${drill.dimensionName}: ${drill.valueLabel}`,
      href: '#',
    })),
  ];

  if (compact) {
    // 紧凑模式：只显示当前层级和返回按钮
    const currentLevel = path[path.length - 1];
    return (
      <SpaceBetween direction="horizontal" size="xs" alignItems="center">
        {canDrillUp && (
          <Button
            variant="icon"
            iconName="arrow-left"
            ariaLabel="返回上一层"
            onClick={() => drillUp()}
          />
        )}
        <Box fontSize="body-s" color="text-body-secondary">
          <Icon name="folder" size="small" /> {currentLevel.dimensionName}: {currentLevel.valueLabel}
        </Box>
        {showResetButton && level > 1 && (
          <Button
            variant="link"
            onClick={reset}
          >
            重置
          </Button>
        )}
      </SpaceBetween>
    );
  }

  return (
    <SpaceBetween direction="horizontal" size="xs" alignItems="center">
      <Box>
        <BreadcrumbGroup
          items={items}
          onFollow={(e) => {
            e.preventDefault();
            const index = items.findIndex(item => item.text === e.detail.text);
            handleItemClick(index);
          }}
          ariaLabel="钻取路径"
        />
      </Box>
      {showResetButton && (
        <Button
          variant="inline-link"
          onClick={reset}
          iconName="undo"
        >
          重置
        </Button>
      )}
    </SpaceBetween>
  );
}
