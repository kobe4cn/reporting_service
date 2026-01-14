#!/bin/bash
# pgvector 安装脚本
# 用于在运行中的 PostgreSQL 容器中安装 pgvector 扩展
# 
# 使用方法:
#   Docker:  ./install-pgvector.sh docker <container_name>
#   Podman:  ./install-pgvector.sh podman <container_id>

set -e

CONTAINER_RUNTIME=${1:-docker}
CONTAINER_NAME=${2:-insightflow-postgres}
PGVECTOR_VERSION=${PGVECTOR_VERSION:-v0.7.1}

echo "========================================="
echo "安装 pgvector 扩展"
echo "容器运行时: $CONTAINER_RUNTIME"
echo "容器名称/ID: $CONTAINER_NAME"
echo "pgvector 版本: $PGVECTOR_VERSION"
echo "========================================="

# 检测 PostgreSQL 版本
echo "检测 PostgreSQL 版本..."
PG_VERSION=$($CONTAINER_RUNTIME exec $CONTAINER_NAME psql -U postgres -t -c "SELECT version();" | grep -oP '\d+' | head -1)
echo "PostgreSQL 版本: $PG_VERSION"

# 进入容器并安装
echo "进入容器安装依赖..."
$CONTAINER_RUNTIME exec -it --user root $CONTAINER_NAME sh <<EOF
set -e

# 检测操作系统
if [ -f /etc/alpine-release ]; then
    echo "检测到 Alpine Linux"
    apk update
    apk add --no-cache git build-base postgresql${PG_VERSION}-dev clang llvm make
    
    # 安装 pgvector
    cd /tmp
    git clone --branch ${PGVECTOR_VERSION} https://github.com/pgvector/pgvector.git
    cd pgvector
    make
    make install
    cd /
    rm -rf /tmp/pgvector
    
elif [ -f /etc/debian_version ]; then
    echo "检测到 Debian/Ubuntu"
    apt-get update
    apt-get install -y git build-essential postgresql-server-dev-${PG_VERSION} make gcc
    
    # 安装 pgvector
    cd /tmp
    git clone --branch ${PGVECTOR_VERSION} https://github.com/pgvector/pgvector.git
    cd pgvector
    make
    make install
    cd /
    rm -rf /tmp/pgvector
    
else
    echo "不支持的操作系统"
    exit 1
fi

echo "pgvector 安装完成！"
EOF

# 创建扩展
echo "创建 vector 扩展..."
$CONTAINER_RUNTIME exec $CONTAINER_NAME psql -U postgres -d insightflow <<EOF
CREATE EXTENSION IF NOT EXISTS vector;
SELECT extversion FROM pg_extension WHERE extname = 'vector';
EOF

echo "========================================="
echo "✅ pgvector 安装成功！"
echo "========================================="
