# Spec: Realtime Streaming

## Overview

完善实时流处理能力，包括 Kafka 集成完善、流处理管道配置 UI、实时仪表板和告警，支持实时监控场景。

## ADDED Requirements

### Requirement: Stream Configuration UI
系统 SHALL 提供此功能。
流配置管理界面。

#### Scenario: Create stream definition
- **Given** 用户进入流管理页面
- **When** 点击"创建流"
- **Then** 打开流配置向导
- **And** 选择数据源类型（Kafka/WebSocket/HTTP）

#### Scenario: Configure Kafka source
- **Given** 选择 Kafka 作为数据源
- **When** 配置连接参数
- **Then** 输入 Broker 地址、Topic、Consumer Group
- **And** 可配置 Schema Registry

#### Scenario: Configure processing pipeline
- **Given** 数据源已配置
- **When** 添加处理步骤
- **Then** 可添加以下处理:
  - Filter - 过滤条件
  - Map - 字段映射
  - Aggregate - 窗口聚合
  - Join - 流连接
  - Deduplicate - 去重

#### Scenario: Configure sink
- **Given** 处理管道已配置
- **When** 配置输出目标
- **Then** 可选择:
  - 仪表板（实时更新）
  - 数据库（持久化）
  - Kafka（另一个 Topic）
  - 告警系统

### Requirement: Window Aggregation
系统 SHALL 提供此功能。
窗口聚合配置。

#### Scenario: Tumbling window
- **Given** 配置聚合步骤
- **When** 选择滚动窗口
- **Then** 设置窗口大小（如 1 分钟）
- **And** 每个窗口产生一个聚合结果

#### Scenario: Sliding window
- **Given** 配置聚合步骤
- **When** 选择滑动窗口
- **Then** 设置窗口大小和滑动间隔
- **And** 窗口重叠产生更平滑的结果

#### Scenario: Session window
- **Given** 配置会话分析
- **When** 选择会话窗口
- **Then** 设置活动间隙阈值
- **And** 按会话聚合数据

### Requirement: Stream Monitoring
系统 SHALL 提供此功能。
流监控仪表板。

#### Scenario: View stream status
- **Given** 有运行中的流
- **When** 查看流列表
- **Then** 显示每个流的状态
- **And** 显示消息率、延迟、错误率

#### Scenario: Stream metrics
- **Given** 选中某个流
- **When** 查看详细指标
- **Then** 显示:
  - 每秒事件数 (EPS)
  - 处理延迟 (P50/P95/P99)
  - 背压状态
  - 检查点信息

#### Scenario: Stream health alerts
- **Given** 流健康异常
- **When** 指标超过阈值
- **Then** 显示告警
- **And** 可配置告警规则

### Requirement: Realtime Dashboard Widget
系统 SHALL 提供此功能。
实时仪表板组件。

#### Scenario: Add realtime widget
- **Given** 用户编辑仪表板
- **When** 添加实时 Widget
- **Then** 选择关联的流
- **And** 配置可视化类型

#### Scenario: Realtime line chart
- **Given** 配置实时折线图
- **When** 流数据到达
- **Then** 图表自动滚动更新
- **And** 保留最近 N 个数据点

#### Scenario: Realtime KPI
- **Given** 配置实时 KPI
- **When** 聚合窗口完成
- **Then** KPI 数值更新
- **And** 显示变化趋势

#### Scenario: Pause/Resume realtime
- **Given** 实时仪表板显示中
- **When** 点击暂停
- **Then** 停止接收新数据
- **And** 可恢复实时更新

### Requirement: Stream Replay
系统 SHALL 提供此功能。
流数据回放。

#### Scenario: Configure replay
- **Given** 需要分析历史数据
- **When** 创建回放任务
- **Then** 指定时间范围
- **And** 设置回放速度（1x/2x/10x）

#### Scenario: Replay to dashboard
- **Given** 回放任务配置完成
- **When** 启动回放
- **Then** 仪表板显示历史数据
- **And** 按时间顺序播放

## MODIFIED Requirements

### REQ-STR-M01: Backend Streaming Service
完善后端流服务。

#### Scenario: Kafka consumer management
- **Given** 配置了 Kafka 流
- **When** 启动流
- **Then** 创建消费者组
- **And** 处理 Rebalance

#### Scenario: Exactly-once processing
- **Given** 流需要精确处理
- **When** 配置语义
- **Then** 支持 Exactly-once 语义
- **And** 使用检查点和事务

### REQ-STR-M02: WebSocket Enhancement
增强 WebSocket 能力。

#### Scenario: Connection recovery
- **Given** WebSocket 连接断开
- **When** 自动重连
- **Then** 使用指数退避
- **And** 恢复订阅状态

#### Scenario: Backpressure handling
- **Given** 客户端处理不过来
- **When** 消息积压
- **Then** 服务端缓冲
- **And** 可配置丢弃策略

## Technical Notes

### 流处理架构

```
                    ┌─────────────┐
                    │   Kafka     │
                    │   Topic     │
                    └──────┬──────┘
                           │
                    ┌──────▼──────┐
                    │  Consumer   │
                    │   Group     │
                    └──────┬──────┘
                           │
         ┌─────────────────┼─────────────────┐
         │                 │                 │
    ┌────▼────┐      ┌────▼────┐      ┌────▼────┐
    │ Filter  │      │   Map   │      │Aggregate│
    └────┬────┘      └────┬────┘      └────┬────┘
         │                 │                 │
         └─────────────────┼─────────────────┘
                           │
              ┌────────────┼────────────┐
              │            │            │
         ┌────▼────┐  ┌────▼────┐  ┌────▼────┐
         │Dashboard│  │Database │  │  Alert  │
         │   Sink  │  │  Sink   │  │  Sink   │
         └─────────┘  └─────────┘  └─────────┘
```

### 组件结构

```
frontend/src/components/streaming/
├── StreamManager.tsx         # 流管理页面
├── StreamEditor.tsx          # 流编辑器
├── PipelineDesigner.tsx      # 管道设计器
├── ProcessingStep.tsx        # 处理步骤
├── WindowConfig.tsx          # 窗口配置
├── StreamMonitor.tsx         # 流监控
├── MetricsChart.tsx          # 指标图表
└── hooks/
    ├── useStreamConfig.ts    # 配置 Hook
    ├── useStreamMetrics.ts   # 指标 Hook
    └── useRealtimeData.ts    # 实时数据 Hook
```

### 性能目标

| 指标 | 目标 |
|------|------|
| 端到端延迟 | <100ms (P99) |
| 吞吐量 | 10K EPS/流 |
| 恢复时间 | <30s |
