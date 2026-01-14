实现总结

  1. 添加的依赖

  - DataFusion 44.0: Apache 查询引擎，支持对文件执行 SQL
  - Arrow 54.0: 列式数据格式，DataFusion 的底层数据结构

  2. 新增功能

  文件数据源 SQL 查询引擎
  ┌──────────┬──────────┬─────────────────────────────────────────┐
  │ 文件类型 │ SQL 支持 │                实现方式                 │
  ├──────────┼──────────┼─────────────────────────────────────────┤
  │ CSV/TSV  │ ✅ 完整  │ DataFusion 原生支持                     │
  ├──────────┼──────────┼─────────────────────────────────────────┤
  │ Parquet  │ ✅ 完整  │ DataFusion 原生支持                     │
  ├──────────┼──────────┼─────────────────────────────────────────┤
  │ Excel    │ ✅ 完整  │ 转换为 Arrow RecordBatch 后注册为内存表 │
  └──────────┴──────────┴─────────────────────────────────────────┘
  支持的 SQL 功能

  - SELECT, WHERE, GROUP BY, ORDER BY, LIMIT
  - 聚合函数: SUM, AVG, COUNT, MIN, MAX
  - 条件表达式: CASE WHEN ... THEN ... ELSE ... END
  - 数学运算: +, -, *, /
  - 比较运算: >, <, >=, <=, =, <>

  3. 你的计算字段场景

  现在可以在数据集中创建这样的计算字段表达式：

  -- 行级计算（推荐）
  IF([item_num] > 0, [unit_price] * [item_num], 0)

  -- 或者使用 CASE WHEN（DataFusion 标准语法）
  CASE WHEN "item_num" > 0 THEN "unit_price" * "item_num" ELSE 0 END

  在报表中：
  - 维度: fk_sales_order
  - 度量: 选择计算字段，聚合方式设为 SUM

  系统会生成类似这样的 SQL：
  SELECT fk_sales_order,
         SUM(CASE WHEN item_num > 0 THEN unit_price * item_num ELSE 0 END) AS order_total
  FROM "Sales_Order_Item"
  GROUP BY fk_sales_order