# Spec: Collaboration Features

## Overview

实现完整的协作功能，包括资源分享、评论系统、通知中心和权限管理界面，支持团队协作分析。

## ADDED Requirements

### Requirement: Share Dialog
系统 SHALL 提供此功能。
资源分享对话框。

#### Scenario: Share dashboard with user
- **Given** 用户打开仪表板的分享对话框
- **When** 输入同事邮箱并选择权限（查看/编辑）
- **Then** 系统发送邀请邮件
- **And** 被邀请者可通过链接访问

#### Scenario: Share with team/group
- **Given** 用户选择分享给团队
- **When** 选择团队和权限
- **Then** 团队所有成员获得访问权限
- **And** 新加入团队的成员自动获得权限

#### Scenario: Generate public link
- **Given** 用户需要分享给外部人员
- **When** 生成公开链接
- **Then** 可设置链接有效期
- **And** 可设置密码保护
- **And** 可设置访问次数限制

#### Scenario: Manage existing shares
- **Given** 资源已分享给多人
- **When** 打开分享管理
- **Then** 显示所有分享对象和权限
- **And** 可修改权限或撤销分享

### Requirement: Comment System
系统 SHALL 提供此功能。
评论和讨论功能。

#### Scenario: Add comment to dashboard
- **Given** 用户查看仪表板
- **When** 点击"添加评论"
- **Then** 打开评论输入框
- **And** 可添加文本和 @提及

#### Scenario: Comment on specific widget
- **Given** 用户查看某个图表
- **When** 右键选择"添加评论"
- **Then** 评论关联到该图表
- **And** 图表显示评论指示器

#### Scenario: Reply to comment
- **Given** 存在评论线程
- **When** 用户回复评论
- **Then** 回复显示在线程中
- **And** 被回复者收到通知

#### Scenario: React to comment
- **Given** 用户查看评论
- **When** 点击表情反应
- **Then** 反应计数增加
- **And** 评论作者收到通知

#### Scenario: Resolve comment thread
- **Given** 讨论已达成结论
- **When** 点击"标记已解决"
- **Then** 线程折叠显示
- **And** 可重新打开

### Requirement: Notification Center
系统 SHALL 提供此功能。
通知中心。

#### Scenario: View notifications
- **Given** 用户有未读通知
- **When** 点击通知图标
- **Then** 显示通知列表
- **And** 按时间倒序排列
- **And** 未读通知有标记

#### Scenario: Notification types
- **Given** 用户订阅了资源
- **When** 发生以下事件
- **Then** 生成相应通知:
  - 资源被分享给你
  - 有人 @提及你
  - 你的评论收到回复
  - 关注的仪表板更新
  - 数据告警触发
  - 报表执行完成

#### Scenario: Mark as read
- **Given** 用户有未读通知
- **When** 点击单条通知
- **Then** 标记为已读
- **And** 可批量标记已读

#### Scenario: Notification preferences
- **Given** 用户打开通知设置
- **When** 配置偏好
- **Then** 可设置每类通知是否接收
- **And** 可设置接收渠道（应用内/邮件/推送）

### Requirement: Activity Feed
系统 SHALL 提供此功能。
活动动态流。

#### Scenario: View recent activities
- **Given** 用户进入工作空间
- **When** 查看活动动态
- **Then** 显示最近的活动列表
- **And** 包括创建、编辑、分享、评论等

#### Scenario: Filter activities
- **Given** 活动列表很长
- **When** 应用过滤器
- **Then** 可按类型过滤（编辑/评论/分享）
- **And** 可按用户过滤
- **And** 可按时间范围过滤

### Requirement: Data Alerts
系统 SHALL 提供此功能。
数据告警功能。

#### Scenario: Create data alert
- **Given** 用户查看某个 KPI 图表
- **When** 点击"创建告警"
- **Then** 打开告警配置界面
- **And** 可设置阈值条件

#### Scenario: Configure alert condition
- **Given** 用户配置告警
- **When** 设置条件
- **Then** 支持以下条件类型:
  - 大于/小于/等于阈值
  - 变化百分比
  - 环比/同比变化
  - 异常检测

#### Scenario: Set alert notification
- **Given** 告警条件配置完成
- **When** 设置通知方式
- **Then** 可选择通知渠道（邮件/应用内/Webhook）
- **And** 可设置通知频率（每次/每小时/每天）

#### Scenario: Alert triggered
- **Given** 数据满足告警条件
- **When** 系统检测到告警
- **Then** 按配置发送通知
- **And** 记录告警历史

## MODIFIED Requirements

### REQ-COL-M01: Backend Collaboration Service Integration
集成后端协作服务。

#### Scenario: Sync shares to backend
- **Given** 前端创建分享
- **When** 调用分享 API
- **Then** 后端记录分享信息
- **And** 更新资源访问权限

### REQ-COL-M02: Real-time Collaboration
实时协作能力。

#### Scenario: See online collaborators
- **Given** 多人同时编辑仪表板
- **When** 打开编辑器
- **Then** 显示在线协作者头像
- **And** 显示他们的光标位置

## Technical Notes

### 组件结构

```
frontend/src/components/collaboration/
├── ShareDialog.tsx           # 分享对话框
├── ShareManager.tsx          # 分享管理
├── CommentThread.tsx         # 评论线程
├── CommentInput.tsx          # 评论输入
├── MentionSelector.tsx       # @提及选择器
├── NotificationCenter.tsx    # 通知中心
├── NotificationItem.tsx      # 通知项
├── NotificationSettings.tsx  # 通知设置
├── ActivityFeed.tsx          # 活动动态
├── DataAlert.tsx             # 数据告警
├── AlertEditor.tsx           # 告警编辑器
└── hooks/
    ├── useSharing.ts         # 分享 Hook
    ├── useComments.ts        # 评论 Hook
    ├── useNotifications.ts   # 通知 Hook
    └── useAlerts.ts          # 告警 Hook
```

### 通知渠道

| 渠道 | 实现方式 |
|------|----------|
| 应用内 | WebSocket 推送 |
| 邮件 | SMTP/SES |
| Webhook | HTTP POST |
