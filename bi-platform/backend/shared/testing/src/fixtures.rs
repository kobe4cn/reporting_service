//! 测试数据生成器
//!
//! 提供各种测试数据的生成方法

use fake::{faker::*, Fake};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// 测试用户
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestUser {
    pub id: String,
    pub email: String,
    pub username: String,
    pub tenant_id: String,
    pub roles: Vec<String>,
}

impl TestUser {
    pub fn random() -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            email: internet::en::SafeEmail().fake(),
            username: internet::en::Username().fake(),
            tenant_id: Uuid::new_v4().to_string(),
            roles: vec!["user".to_string()],
        }
    }

    pub fn admin() -> Self {
        let mut user = Self::random();
        user.roles = vec!["admin".to_string(), "user".to_string()];
        user
    }

    pub fn with_tenant(tenant_id: &str) -> Self {
        let mut user = Self::random();
        user.tenant_id = tenant_id.to_string();
        user
    }
}

/// 测试租户
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestTenant {
    pub id: String,
    pub name: String,
    pub plan: String,
    pub settings: HashMap<String, serde_json::Value>,
}

impl TestTenant {
    pub fn random() -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: company::en::CompanyName().fake(),
            plan: "enterprise".to_string(),
            settings: HashMap::new(),
        }
    }

    pub fn with_plan(plan: &str) -> Self {
        let mut tenant = Self::random();
        tenant.plan = plan.to_string();
        tenant
    }
}

/// 测试数据源
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestDataSource {
    pub id: String,
    pub tenant_id: String,
    pub name: String,
    pub source_type: String,
    pub connection_string: String,
}

impl TestDataSource {
    pub fn random() -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            tenant_id: Uuid::new_v4().to_string(),
            name: format!("{} Database", company::en::CompanyName().fake::<String>()),
            source_type: "postgresql".to_string(),
            connection_string: "postgres://test:test@localhost:5432/test".to_string(),
        }
    }

    pub fn postgresql() -> Self {
        let mut ds = Self::random();
        ds.source_type = "postgresql".to_string();
        ds
    }

    pub fn mysql() -> Self {
        let mut ds = Self::random();
        ds.source_type = "mysql".to_string();
        ds.connection_string = "mysql://test:test@localhost:3306/test".to_string();
        ds
    }

    pub fn clickhouse() -> Self {
        let mut ds = Self::random();
        ds.source_type = "clickhouse".to_string();
        ds.connection_string = "clickhouse://test:test@localhost:9000/test".to_string();
        ds
    }
}

/// 测试数据集
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestDataset {
    pub id: String,
    pub tenant_id: String,
    pub name: String,
    pub source_id: String,
    pub sql_query: String,
}

impl TestDataset {
    pub fn random() -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            tenant_id: Uuid::new_v4().to_string(),
            name: format!("{} Dataset", lorem::en::Word().fake::<String>()),
            source_id: Uuid::new_v4().to_string(),
            sql_query: "SELECT * FROM users".to_string(),
        }
    }

    pub fn with_source(source_id: &str) -> Self {
        let mut ds = Self::random();
        ds.source_id = source_id.to_string();
        ds
    }
}

/// 测试仪表板
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestDashboard {
    pub id: String,
    pub tenant_id: String,
    pub name: String,
    pub owner_id: String,
    pub is_public: bool,
}

impl TestDashboard {
    pub fn random() -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            tenant_id: Uuid::new_v4().to_string(),
            name: format!("{} Dashboard", lorem::en::Word().fake::<String>()),
            owner_id: Uuid::new_v4().to_string(),
            is_public: false,
        }
    }

    pub fn public() -> Self {
        let mut db = Self::random();
        db.is_public = true;
        db
    }
}

/// 测试图表
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestChart {
    pub id: String,
    pub dashboard_id: String,
    pub name: String,
    pub chart_type: String,
    pub config: serde_json::Value,
}

impl TestChart {
    pub fn random() -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            dashboard_id: Uuid::new_v4().to_string(),
            name: format!("{} Chart", lorem::en::Word().fake::<String>()),
            chart_type: "line".to_string(),
            config: serde_json::json!({
                "x_axis": "date",
                "y_axis": "value",
                "aggregation": "sum"
            }),
        }
    }

    pub fn line() -> Self {
        Self::random()
    }

    pub fn bar() -> Self {
        let mut chart = Self::random();
        chart.chart_type = "bar".to_string();
        chart
    }

    pub fn pie() -> Self {
        let mut chart = Self::random();
        chart.chart_type = "pie".to_string();
        chart
    }

    pub fn table() -> Self {
        let mut chart = Self::random();
        chart.chart_type = "table".to_string();
        chart
    }
}

/// 测试查询
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestQuery {
    pub id: String,
    pub tenant_id: String,
    pub dataset_id: String,
    pub sql: String,
    pub parameters: HashMap<String, serde_json::Value>,
}

impl TestQuery {
    pub fn random() -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            tenant_id: Uuid::new_v4().to_string(),
            dataset_id: Uuid::new_v4().to_string(),
            sql: "SELECT * FROM sales WHERE date >= :start_date".to_string(),
            parameters: HashMap::from([
                ("start_date".to_string(), serde_json::json!("2024-01-01")),
            ]),
        }
    }

    pub fn with_dataset(dataset_id: &str) -> Self {
        let mut query = Self::random();
        query.dataset_id = dataset_id.to_string();
        query
    }
}

/// 生成测试数据行
pub fn generate_test_rows(count: usize) -> Vec<HashMap<String, serde_json::Value>> {
    (0..count)
        .map(|i| {
            HashMap::from([
                ("id".to_string(), serde_json::json!(i + 1)),
                ("name".to_string(), serde_json::json!(name::en::Name().fake::<String>())),
                ("email".to_string(), serde_json::json!(internet::en::SafeEmail().fake::<String>())),
                ("value".to_string(), serde_json::json!((1..1000).fake::<i32>())),
                ("date".to_string(), serde_json::json!(chrono::Utc::now().format("%Y-%m-%d").to_string())),
            ])
        })
        .collect()
}

/// 生成时间序列数据
pub fn generate_time_series(days: i64, metric_name: &str) -> Vec<HashMap<String, serde_json::Value>> {
    let now = chrono::Utc::now();
    (0..days)
        .map(|i| {
            let date = now - chrono::Duration::days(days - i - 1);
            HashMap::from([
                ("date".to_string(), serde_json::json!(date.format("%Y-%m-%d").to_string())),
                (metric_name.to_string(), serde_json::json!((100..1000).fake::<i32>())),
            ])
        })
        .collect()
}

/// 生成分类数据
pub fn generate_categorical_data(categories: &[&str], metric_name: &str) -> Vec<HashMap<String, serde_json::Value>> {
    categories
        .iter()
        .map(|cat| {
            HashMap::from([
                ("category".to_string(), serde_json::json!(cat)),
                (metric_name.to_string(), serde_json::json!((10..100).fake::<i32>())),
            ])
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_generation() {
        let user = TestUser::random();
        assert!(!user.id.is_empty());
        assert!(user.email.contains('@'));
        assert_eq!(user.roles, vec!["user"]);

        let admin = TestUser::admin();
        assert!(admin.roles.contains(&"admin".to_string()));
    }

    #[test]
    fn test_data_generation() {
        let rows = generate_test_rows(10);
        assert_eq!(rows.len(), 10);

        let time_series = generate_time_series(7, "sales");
        assert_eq!(time_series.len(), 7);

        let categorical = generate_categorical_data(&["A", "B", "C"], "count");
        assert_eq!(categorical.len(), 3);
    }
}
