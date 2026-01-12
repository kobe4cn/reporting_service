//! SQL Server 连接器
//!
//! 使用 TDS 协议连接 Microsoft SQL Server。
//! 生产环境建议使用 `tiberius` crate 实现完整的 TDS 协议支持。
//!
//! 注意：需要在 Cargo.toml 中添加以下依赖：
//! ```toml
//! tiberius = { version = "0.12", default-features = false, features = ["rustls"] }
//! tokio-util = { version = "0.7", features = ["compat"] }
//! ```

use async_trait::async_trait;
use serde::Deserialize;

use super::{
    ColumnDetailMetadata, ColumnMetadata, ConnectionInfo, Connector, ConnectorError,
    QueryResult, SchemaMetadata, TableMetadata,
};

/// SQL Server 连接配置
#[derive(Debug, Deserialize)]
pub struct SQLServerConfig {
    /// 服务器主机
    pub host: String,
    /// 端口 (默认 1433)
    #[serde(default = "default_port")]
    pub port: u16,
    /// 数据库名称
    pub database: String,
    /// 用户名
    pub username: String,
    /// 密码
    pub password: String,
    /// 实例名称 (可选，用于命名实例)
    #[serde(default)]
    pub instance_name: Option<String>,
    /// 是否使用加密连接
    #[serde(default = "default_true")]
    pub encrypt: bool,
    /// 是否信任服务器证书
    #[serde(default)]
    pub trust_server_certificate: bool,
    /// 连接超时秒数
    #[serde(default = "default_timeout")]
    pub connection_timeout_seconds: u64,
}

fn default_port() -> u16 {
    1433
}

fn default_true() -> bool {
    true
}

fn default_timeout() -> u64 {
    30
}

/// SQL Server 连接器
///
/// 当前实现为占位符，完整实现需要引入 `tiberius` crate。
/// 如果环境中已配置 ODBC，也可以考虑使用 ODBC 驱动。
pub struct SQLServerConnector {
    config: SQLServerConfig,
}

impl SQLServerConnector {
    /// 创建 SQL Server 连接器
    pub fn new(config: &serde_json::Value) -> Result<Self, ConnectorError> {
        let config: SQLServerConfig = serde_json::from_value(config.clone())
            .map_err(|e| ConnectorError::InvalidConfig(e.to_string()))?;

        Ok(Self { config })
    }

    /// 获取连接字符串 (ADO.NET 格式)
    #[allow(dead_code)]
    fn connection_string(&self) -> String {
        let mut conn_str = format!(
            "Server={},{};Database={};User Id={};Password={};Encrypt={};TrustServerCertificate={}",
            self.config.host,
            self.config.port,
            self.config.database,
            self.config.username,
            self.config.password,
            self.config.encrypt,
            self.config.trust_server_certificate
        );

        if let Some(ref instance) = self.config.instance_name {
            conn_str = format!(
                "Server={}\\{};Database={};User Id={};Password={};Encrypt={};TrustServerCertificate={}",
                self.config.host,
                instance,
                self.config.database,
                self.config.username,
                self.config.password,
                self.config.encrypt,
                self.config.trust_server_certificate
            );
        }

        conn_str
    }
}

#[async_trait]
impl Connector for SQLServerConnector {
    async fn test_connection(&self) -> Result<ConnectionInfo, ConnectorError> {
        // TODO: 使用 tiberius 实现实际连接测试
        //
        // 示例代码 (需要 tiberius 依赖):
        // ```rust
        // use tiberius::{Client, Config, AuthMethod};
        // use tokio_util::compat::TokioAsyncWriteCompatExt;
        //
        // let mut config = Config::new();
        // config.host(&self.config.host);
        // config.port(self.config.port);
        // config.authentication(AuthMethod::sql_server(&self.config.username, &self.config.password));
        // config.database(&self.config.database);
        //
        // if self.config.trust_server_certificate {
        //     config.trust_cert();
        // }
        //
        // let tcp = TcpStream::connect(config.get_addr()).await?;
        // let client = Client::connect(config, tcp.compat_write()).await?;
        //
        // let row = client.query("SELECT @@VERSION", &[]).await?.into_row().await?;
        // let version: &str = row.get(0)?;
        // ```

        Err(ConnectorError::UnsupportedOperation(
            "SQL Server 连接器需要添加 tiberius 依赖。请在 Cargo.toml 中添加：\n\
             tiberius = { version = \"0.12\", default-features = false, features = [\"rustls\"] }".to_string()
        ))
    }

    async fn execute_query(
        &self,
        _sql: &str,
        _params: &[serde_json::Value],
    ) -> Result<QueryResult, ConnectorError> {
        // TODO: 实现实际查询执行
        //
        // 使用 tiberius 执行查询:
        // ```rust
        // let mut stream = client.query(sql, params).await?;
        //
        // let columns: Vec<ColumnMetadata> = stream.columns().iter().map(|col| {
        //     ColumnMetadata {
        //         name: col.name().to_string(),
        //         data_type: format!("{:?}", col.column_type()),
        //         nullable: col.is_nullable().unwrap_or(true),
        //     }
        // }).collect();
        //
        // let mut rows = Vec::new();
        // while let Some(row) = stream.try_next().await? {
        //     let row_data: Vec<Value> = (0..columns.len())
        //         .map(|i| row_to_json_value(&row, i))
        //         .collect();
        //     rows.push(row_data);
        // }
        // ```

        Err(ConnectorError::UnsupportedOperation(
            "SQL Server 连接器需要添加 tiberius 依赖".to_string()
        ))
    }

    async fn get_schemas(&self) -> Result<Vec<SchemaMetadata>, ConnectorError> {
        // SQL Server 使用 sys.schemas 系统视图
        //
        // 查询示例:
        // ```sql
        // SELECT
        //     s.name,
        //     CASE WHEN s.name IN ('sys', 'INFORMATION_SCHEMA', 'guest') THEN 1 ELSE 0 END AS is_system
        // FROM sys.schemas s
        // WHERE s.name NOT LIKE 'db_%'
        // ORDER BY s.name
        // ```

        Err(ConnectorError::UnsupportedOperation(
            "SQL Server 连接器需要添加 tiberius 依赖".to_string()
        ))
    }

    async fn get_tables(&self, _schema: &str) -> Result<Vec<TableMetadata>, ConnectorError> {
        // SQL Server 使用 INFORMATION_SCHEMA.TABLES
        //
        // 查询示例:
        // ```sql
        // SELECT
        //     t.TABLE_SCHEMA AS schema_name,
        //     t.TABLE_NAME AS table_name,
        //     t.TABLE_TYPE,
        //     p.rows AS row_count,
        //     ep.value AS comment
        // FROM INFORMATION_SCHEMA.TABLES t
        // LEFT JOIN sys.tables st ON st.name = t.TABLE_NAME
        // LEFT JOIN sys.partitions p ON st.object_id = p.object_id AND p.index_id IN (0, 1)
        // LEFT JOIN sys.extended_properties ep ON st.object_id = ep.major_id AND ep.minor_id = 0 AND ep.name = 'MS_Description'
        // WHERE t.TABLE_SCHEMA = @schema
        // ORDER BY t.TABLE_NAME
        // ```

        Err(ConnectorError::UnsupportedOperation(
            "SQL Server 连接器需要添加 tiberius 依赖".to_string()
        ))
    }

    async fn get_columns(
        &self,
        _schema: &str,
        _table: &str,
    ) -> Result<Vec<ColumnDetailMetadata>, ConnectorError> {
        // SQL Server 使用 INFORMATION_SCHEMA.COLUMNS 和 sys.columns
        //
        // 查询示例:
        // ```sql
        // SELECT
        //     c.COLUMN_NAME,
        //     c.ORDINAL_POSITION,
        //     c.DATA_TYPE,
        //     c.CHARACTER_MAXIMUM_LENGTH,
        //     c.NUMERIC_PRECISION,
        //     c.NUMERIC_SCALE,
        //     CASE WHEN c.IS_NULLABLE = 'YES' THEN 1 ELSE 0 END AS nullable,
        //     c.COLUMN_DEFAULT,
        //     CASE WHEN pk.COLUMN_NAME IS NOT NULL THEN 1 ELSE 0 END AS is_primary_key,
        //     CASE WHEN fk.COLUMN_NAME IS NOT NULL THEN 1 ELSE 0 END AS is_foreign_key,
        //     ep.value AS comment
        // FROM INFORMATION_SCHEMA.COLUMNS c
        // LEFT JOIN (
        //     SELECT ku.COLUMN_NAME
        //     FROM INFORMATION_SCHEMA.TABLE_CONSTRAINTS tc
        //     JOIN INFORMATION_SCHEMA.KEY_COLUMN_USAGE ku ON tc.CONSTRAINT_NAME = ku.CONSTRAINT_NAME
        //     WHERE tc.CONSTRAINT_TYPE = 'PRIMARY KEY' AND tc.TABLE_SCHEMA = @schema AND tc.TABLE_NAME = @table
        // ) pk ON pk.COLUMN_NAME = c.COLUMN_NAME
        // LEFT JOIN (
        //     SELECT ku.COLUMN_NAME
        //     FROM INFORMATION_SCHEMA.TABLE_CONSTRAINTS tc
        //     JOIN INFORMATION_SCHEMA.KEY_COLUMN_USAGE ku ON tc.CONSTRAINT_NAME = ku.CONSTRAINT_NAME
        //     WHERE tc.CONSTRAINT_TYPE = 'FOREIGN KEY' AND tc.TABLE_SCHEMA = @schema AND tc.TABLE_NAME = @table
        // ) fk ON fk.COLUMN_NAME = c.COLUMN_NAME
        // LEFT JOIN sys.columns sc ON sc.name = c.COLUMN_NAME
        // LEFT JOIN sys.tables st ON st.name = c.TABLE_NAME AND st.object_id = sc.object_id
        // LEFT JOIN sys.extended_properties ep ON st.object_id = ep.major_id AND sc.column_id = ep.minor_id AND ep.name = 'MS_Description'
        // WHERE c.TABLE_SCHEMA = @schema AND c.TABLE_NAME = @table
        // ORDER BY c.ORDINAL_POSITION
        // ```

        Err(ConnectorError::UnsupportedOperation(
            "SQL Server 连接器需要添加 tiberius 依赖".to_string()
        ))
    }

    async fn preview_data(
        &self,
        _schema: &str,
        _table: &str,
        _limit: u32,
    ) -> Result<QueryResult, ConnectorError> {
        // SQL Server 使用 TOP 而不是 LIMIT
        //
        // 查询示例:
        // ```sql
        // SELECT TOP (@limit) * FROM [schema].[table]
        // ```

        Err(ConnectorError::UnsupportedOperation(
            "SQL Server 连接器需要添加 tiberius 依赖".to_string()
        ))
    }

    fn connector_type(&self) -> &'static str {
        "sqlserver"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_parsing() {
        let config = serde_json::json!({
            "host": "localhost",
            "port": 1433,
            "database": "master",
            "username": "sa",
            "password": "YourStrong@Password"
        });

        let connector = SQLServerConnector::new(&config).unwrap();
        assert_eq!(connector.config.host, "localhost");
        assert_eq!(connector.config.port, 1433);
        assert_eq!(connector.config.database, "master");
        assert!(connector.config.encrypt); // default is true
    }

    #[test]
    fn test_connection_string() {
        let config = serde_json::json!({
            "host": "localhost",
            "port": 1433,
            "database": "master",
            "username": "sa",
            "password": "password123",
            "encrypt": true,
            "trust_server_certificate": true
        });

        let connector = SQLServerConnector::new(&config).unwrap();
        let conn_str = connector.connection_string();

        assert!(conn_str.contains("Server=localhost,1433"));
        assert!(conn_str.contains("Database=master"));
        assert!(conn_str.contains("User Id=sa"));
    }

    #[test]
    fn test_named_instance() {
        let config = serde_json::json!({
            "host": "localhost",
            "database": "master",
            "username": "sa",
            "password": "password123",
            "instance_name": "SQLEXPRESS"
        });

        let connector = SQLServerConnector::new(&config).unwrap();
        let conn_str = connector.connection_string();

        assert!(conn_str.contains("Server=localhost\\SQLEXPRESS"));
    }
}
