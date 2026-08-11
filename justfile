# 常用命令

# Rust 检查
check:
    cargo check --all

# 运行所有测试
test:
    cargo test --all

# 运行测试（含输出）
test-verbose:
    cargo test --all -- --nocapture

# 静态检查 + 自动修复
lint:
    cargo clippy --all --fix --allow-dirty --allow-staged

# 静态检查（严格）
lint-strict:
    cargo clippy --all -- -D warnings

# 格式化
fmt:
    cargo fmt --all

# 清理构建产物
clean:
    cargo clean && rm -rf dist

# 更新依赖
update:
    cargo update && npm update

# 前端开发
dev:
    npm run dev

# 前端构建
build-fe:
    npm run build

# Tauri 桌面开发（含热更新）
tauri-dev:
    cargo tauri dev

# Tauri 桌面构建
tauri-build:
    cargo tauri build

# 列出所有可用命令
list:
    just --list
