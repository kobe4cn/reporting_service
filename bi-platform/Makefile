# InsightFlow BI Platform - Makefile
# 开发和构建命令集合

.PHONY: help dev dev-backend dev-frontend build test clean docker-up docker-down lint fmt

# 默认目标
help:
	@echo "InsightFlow BI Platform - 可用命令:"
	@echo ""
	@echo "  开发命令:"
	@echo "    make dev            - 启动完整开发环境 (Docker + Backend + Frontend)"
	@echo "    make dev-backend    - 仅启动后端服务"
	@echo "    make dev-frontend   - 仅启动前端开发服务器"
	@echo ""
	@echo "  Docker 命令:"
	@echo "    make docker-up      - 启动 Docker 基础设施服务"
	@echo "    make docker-down    - 停止 Docker 服务"
	@echo "    make docker-logs    - 查看 Docker 日志"
	@echo ""
	@echo "  构建命令:"
	@echo "    make build          - 构建所有组件"
	@echo "    make build-backend  - 构建后端服务"
	@echo "    make build-frontend - 构建前端应用"
	@echo ""
	@echo "  测试命令:"
	@echo "    make test           - 运行所有测试"
	@echo "    make test-backend   - 运行后端测试"
	@echo "    make test-frontend  - 运行前端测试"
	@echo ""
	@echo "  代码质量:"
	@echo "    make lint           - 运行代码检查"
	@echo "    make fmt            - 格式化代码"
	@echo ""
	@echo "  其他:"
	@echo "    make clean          - 清理构建产物"
	@echo "    make setup          - 首次设置开发环境"

# ============== 开发命令 ==============

dev: docker-up
	@echo "启动开发环境..."
	@make -j2 dev-backend dev-frontend

dev-backend:
	@echo "启动后端服务..."
	cd backend && cargo watch -x 'run --bin api-gateway'

dev-frontend:
	@echo "启动前端开发服务器..."
	cd frontend && npm run dev

# ============== Docker 命令 ==============

docker-up:
	@echo "启动 Docker 基础设施..."
	docker-compose up -d
	@echo "等待服务就绪..."
	@sleep 5
	@docker-compose ps

docker-down:
	@echo "停止 Docker 服务..."
	docker-compose down

docker-logs:
	docker-compose logs -f

docker-clean:
	docker-compose down -v
	docker system prune -f

# ============== 构建命令 ==============

build: build-backend build-frontend
	@echo "构建完成!"

build-backend:
	@echo "构建后端服务..."
	cd backend && cargo build --release

build-frontend:
	@echo "构建前端应用..."
	cd frontend && npm run build

# ============== 测试命令 ==============

test: test-backend test-frontend
	@echo "所有测试完成!"

test-backend:
	@echo "运行后端测试..."
	cd backend && cargo test

test-frontend:
	@echo "运行前端测试..."
	cd frontend && npm run test

# ============== 代码质量 ==============

lint: lint-backend lint-frontend
	@echo "代码检查完成!"

lint-backend:
	@echo "检查后端代码..."
	cd backend && cargo clippy -- -D warnings

lint-frontend:
	@echo "检查前端代码..."
	cd frontend && npm run lint

fmt: fmt-backend fmt-frontend
	@echo "代码格式化完成!"

fmt-backend:
	@echo "格式化后端代码..."
	cd backend && cargo fmt

fmt-frontend:
	@echo "格式化前端代码..."
	cd frontend && npm run format

# ============== 数据库迁移 ==============

db-migrate:
	@echo "运行数据库迁移..."
	cd backend && cargo run --bin migration -- up

db-rollback:
	@echo "回滚数据库迁移..."
	cd backend && cargo run --bin migration -- down

db-reset:
	@echo "重置数据库..."
	cd backend && cargo run --bin migration -- fresh

# ============== 其他 ==============

clean:
	@echo "清理构建产物..."
	cd backend && cargo clean
	cd frontend && rm -rf node_modules dist
	@echo "清理完成!"

setup:
	@echo "设置开发环境..."
	@echo "1. 安装 Rust 依赖..."
	cd backend && cargo fetch
	@echo "2. 安装前端依赖..."
	cd frontend && npm install
	@echo "3. 复制环境配置..."
	cp -n .env.example .env || true
	@echo "4. 启动 Docker 服务..."
	@make docker-up
	@echo ""
	@echo "开发环境设置完成!"
	@echo "运行 'make dev' 启动开发服务器"

# 检查必要的工具
check-deps:
	@command -v cargo >/dev/null 2>&1 || { echo "需要安装 Rust/Cargo"; exit 1; }
	@command -v node >/dev/null 2>&1 || { echo "需要安装 Node.js"; exit 1; }
	@command -v docker >/dev/null 2>&1 || { echo "需要安装 Docker"; exit 1; }
	@echo "所有依赖已就绪!"
