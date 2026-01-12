# InsightFlow BI 平台 - 问题排查指南

## 编译问题

### 问题：Rust 版本不兼容

**症状**：
```
error[E0658]: edition 2024 is unstable
```

**解决方案**：
```bash
# 更新到最新稳定版
rustup update stable
rustup default stable

# 确认版本 >= 1.82
rustc --version
```

### 问题：依赖解析失败

**症状**：
```
error: failed to select a version for `xxx`
```

**解决方案**：
```bash
# 清除缓存
cargo clean
rm -rf ~/.cargo/.package-cache

# 更新依赖
cargo update
```

### 问题：类型不匹配错误

**症状**：
```
error[E0308]: mismatched types
```

**排查步骤**：
1. 检查 Axum 版本（项目使用 0.8）
2. 检查 tower-http 版本（项目使用 0.6）
3. 确认 async_trait 使用方式（Axum 0.8 使用原生 async trait）

### 问题：模块找不到

**症状**：
```
error[E0432]: unresolved import
```

**排查步骤**：
1. 检查 Cargo.toml 中的依赖声明
2. 确认 workspace 依赖配置
3. 检查 `mod.rs` 或模块声明

## 运行时问题

### 问题：数据库连接失败

**症状**：
```
Error: failed to connect to database
Connection refused (os error 111)
```

**排查步骤**：

1. 检查 PostgreSQL 是否运行：
```bash
docker ps | grep postgres
# 或
pg_isready -h localhost -p 5432
```

2. 检查环境变量：
```bash
echo $DATABASE_URL
```

3. 测试连接：
```bash
psql $DATABASE_URL -c "SELECT 1"
```

4. 检查连接参数：
```bash
# 确认格式正确
# postgres://user:password@host:port/database
```

### 问题：Redis 连接失败

**症状**：
```
Error: redis connection refused
```

**排查步骤**：

1. 检查 Redis 是否运行：
```bash
redis-cli ping
# 应返回 PONG
```

2. 检查环境变量：
```bash
echo $REDIS_URL
```

3. 检查 Redis 日志：
```bash
docker logs redis
```

### 问题：NATS 连接失败

**症状**：
```
Error: NATS connection failed
```

**排查步骤**：

1. 检查 NATS 是否运行：
```bash
docker ps | grep nats
```

2. 检查 NATS 监控：
```bash
curl http://localhost:8222/varz
```

3. 检查环境变量：
```bash
echo $NATS_URL
```

### 问题：JWT 认证失败

**症状**：
```json
{"error": {"code": "UNAUTHORIZED", "message": "Invalid token"}}
```

**排查步骤**：

1. 检查 Token 是否过期
2. 检查 `JWT_SECRET` 环境变量是否一致
3. 验证 Token 格式：
```bash
# 解码 JWT（仅用于调试）
echo "your-token" | cut -d. -f2 | base64 -d
```

### 问题：服务启动超时

**症状**：
```
Service failed to start within timeout
```

**排查步骤**：

1. 检查依赖服务是否就绪
2. 检查端口是否被占用：
```bash
lsof -i :8000
```

3. 增加启动超时时间（如果可配置）
4. 检查服务日志

## 查询问题

### 问题：查询超时

**症状**：
```json
{"error": {"code": "TIMEOUT", "message": "Query execution timeout"}}
```

**排查步骤**：

1. 检查查询复杂度
2. 添加适当的索引
3. 使用 EXPLAIN 分析查询计划：
```sql
EXPLAIN ANALYZE SELECT ...;
```

4. 考虑使用缓存

### 问题：查询结果不正确

**排查步骤**：

1. 检查数据集定义（维度、度量）
2. 检查过滤条件
3. 检查聚合方式
4. 直接在数据库执行生成的 SQL 验证

### 问题：缓存未命中

**症状**：查询总是很慢，即使相同查询

**排查步骤**：

1. 检查缓存配置：
```bash
redis-cli GET "query:hash:xxx"
```

2. 检查缓存 TTL 设置
3. 确认缓存键生成逻辑

## 性能问题

### 问题：API 响应慢

**排查步骤**：

1. 启用详细日志：
```bash
RUST_LOG=debug cargo run
```

2. 检查慢查询日志
3. 使用追踪工具：
```bash
# 查看 OpenTelemetry 追踪
```

4. 检查连接池使用情况

### 问题：内存使用过高

**排查步骤**：

1. 检查查询结果集大小
2. 检查缓存大小限制
3. 使用分页避免大结果集
4. 监控内存使用：
```bash
ps aux | grep insightflow
```

### 问题：CPU 使用过高

**排查步骤**：

1. 检查是否有死循环
2. 检查并发查询数量
3. 使用 profiler 分析热点

## 日志和监控

### 日志级别配置

```bash
# 设置全局日志级别
RUST_LOG=info

# 设置特定模块日志级别
RUST_LOG=info,insightflow_query_engine=debug

# 输出 JSON 格式日志
LOG_FORMAT=json
```

### 常见日志位置

- 应用日志：stdout/stderr
- PostgreSQL 日志：`/var/log/postgresql/`
- Redis 日志：`docker logs redis`
- NATS 日志：`docker logs nats`

### 健康检查端点

```bash
# API Gateway 健康检查
curl http://localhost:8000/health

# 就绪检查（检查所有依赖）
curl http://localhost:8000/ready
```

## 待修复的编译问题

以下服务目前存在编译错误，正在修复中：

### streaming-service (13 个错误)
- chrono API 变更相关问题
- 类型不匹配问题

### report-service (25 个错误)
- ExportContext 结构体字段不匹配
- ExportResult 类型问题

### datasource-service (13 个错误)
- MySQL 支持相关问题
- 连接器接口不匹配

### query-engine (6 个错误)
- sqlx 类型相关问题

### quality-service (127 个错误)
- 模型字段与代码不匹配
- 服务方法签名问题

## 获取帮助

如果以上方法无法解决问题：

1. 查看 GitHub Issues
2. 检查项目文档
3. 提交新 Issue，包含：
   - 错误信息
   - 复现步骤
   - 环境信息（OS、Rust 版本、依赖版本）
   - 相关日志
