//! 数据库种子脚本
//!
//! 创建初始租户、管理员用户和测试数据

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
    Argon2,
};
use chrono::Utc;
use sea_orm::{ColumnTrait, Database, EntityTrait, QueryFilter, Set};
use insightflow_common::config::AppConfig;
use insightflow_domain::entities::tenant::{
    ActiveModel as TenantActiveModel, Column as TenantColumn, Entity as TenantEntity,
    Model as TenantModel, TenantPlan, TenantStatus,
};
use insightflow_domain::entities::user::{
    ActiveModel as UserActiveModel, Column as UserColumn, Entity as UserEntity,
    Model as UserModel, UserRole, UserStatus,
};
use uuid::Uuid;

// 预定义的 UUID
const DEFAULT_TENANT_ID: &str = "00000000-0000-0000-0000-000000000001";
const ADMIN_USER_ID: &str = "00000000-0000-0000-0000-000000000002";
const DEMO_USER_ID: &str = "00000000-0000-0000-0000-000000000003";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 加载配置
    dotenvy::dotenv().ok();
    let config = AppConfig::load()?;

    println!("InsightFlow Seed Script");
    println!("=======================\n");

    // 连接数据库
    println!("Connecting to database...");
    let db = Database::connect(&config.database.url).await?;
    println!("Database connected.\n");

    let tenant_uuid = Uuid::parse_str(DEFAULT_TENANT_ID)?;

    // ========================================
    // 步骤1: 创建默认租户
    // ========================================
    let existing_tenant: Option<TenantModel> = TenantEntity::find()
        .filter(TenantColumn::Id.eq(tenant_uuid))
        .one(&db)
        .await?;

    if existing_tenant.is_some() {
        println!("Default tenant already exists.");
        println!("Skipping tenant creation.\n");
    } else {
        let now = Utc::now();
        let tenant = TenantActiveModel {
            id: Set(tenant_uuid),
            name: Set("默认租户".to_string()),
            slug: Set("default".to_string()),
            status: Set(TenantStatus::Active),
            plan: Set(TenantPlan::Professional),
            settings: Set(Some(serde_json::json!({
                "locale": "zh-CN",
                "timezone": "Asia/Shanghai",
                "theme": "light"
            }))),
            quotas: Set(Some(serde_json::json!({
                "max_users": 100,
                "max_datasources": 50,
                "max_datasets": 200,
                "max_dashboards": 100,
                "max_reports": 50,
                "max_storage_gb": 100,
                "max_query_rows": 10000000
            }))),
            created_at: Set(now),
            updated_at: Set(now),
            deleted_at: Set(None),
        };

        TenantEntity::insert(tenant).exec(&db).await?;
        println!("Default tenant created:");
        println!("  ID: {}", DEFAULT_TENANT_ID);
        println!("  Name: 默认租户");
        println!("  Slug: default");
        println!();
    }

    // ========================================
    // 步骤2: 创建管理员用户
    // ========================================
    let admin_email: &str = "admin@insightflow.io";
    let existing_admin: Option<UserModel> = UserEntity::find()
        .filter(UserColumn::Email.eq(admin_email))
        .one(&db)
        .await?;

    if existing_admin.is_some() {
        println!("Admin user '{}' already exists.", admin_email);
        println!("Skipping admin user creation.\n");
    } else {
        // 创建密码哈希
        let password = "Admin@123";
        let argon2 = Argon2::default();
        let salt = SaltString::generate(&mut OsRng);
        let password_hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| anyhow::anyhow!("Password hashing failed: {}", e))?
            .to_string();

        // 创建管理员用户
        let now = Utc::now();
        let admin_user = UserActiveModel {
            id: Set(Uuid::parse_str(ADMIN_USER_ID)?),
            tenant_id: Set(tenant_uuid),
            email: Set(admin_email.to_string()),
            password_hash: Set(Some(password_hash)),
            name: Set("系统管理员".to_string()),
            avatar_url: Set(None),
            status: Set(UserStatus::Active),
            role: Set(UserRole::Admin),
            preferences: Set(Some(serde_json::json!({"theme": "light", "language": "zh-CN"}))),
            last_login_at: Set(None),
            created_at: Set(now),
            updated_at: Set(now),
            deleted_at: Set(None),
        };

        UserEntity::insert(admin_user).exec(&db).await?;
        println!("Admin user created:");
        println!("  Email: {}", admin_email);
        println!("  Password: {}", password);
        println!();
    }

    // ========================================
    // 步骤3: 创建演示用户
    // ========================================
    let demo_email = "demo@insightflow.io";
    let existing_demo: Option<UserModel> = UserEntity::find()
        .filter(UserColumn::Email.eq(demo_email))
        .one(&db)
        .await?;

    if existing_demo.is_some() {
        println!("Demo user '{}' already exists.", demo_email);
        println!("Skipping demo user creation.\n");
    } else {
        let password = "Demo@123";
        let argon2 = Argon2::default();
        let salt = SaltString::generate(&mut OsRng);
        let password_hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| anyhow::anyhow!("Password hashing failed: {}", e))?
            .to_string();

        let now = Utc::now();
        let demo_user = UserActiveModel {
            id: Set(Uuid::parse_str(DEMO_USER_ID)?),
            tenant_id: Set(tenant_uuid),
            email: Set(demo_email.to_string()),
            password_hash: Set(Some(password_hash)),
            name: Set("演示用户".to_string()),
            avatar_url: Set(None),
            status: Set(UserStatus::Active),
            role: Set(UserRole::Viewer),
            preferences: Set(Some(serde_json::json!({"theme": "light", "language": "zh-CN"}))),
            last_login_at: Set(None),
            created_at: Set(now),
            updated_at: Set(now),
            deleted_at: Set(None),
        };

        UserEntity::insert(demo_user).exec(&db).await?;
        println!("Demo user created:");
        println!("  Email: {}", demo_email);
        println!("  Password: {}", password);
        println!();
    }

    println!("Seed complete!");
    println!("\n=== 测试账户 ===");
    println!("管理员: admin@insightflow.io / Admin@123");
    println!("演示: demo@insightflow.io / Demo@123");

    Ok(())
}
