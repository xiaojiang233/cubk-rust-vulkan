# 钓蟹达人 · Rust + Vulkan

**[在线试玩 WebAssembly 版](https://xn--yus296h.space/cubk-rust-vulkan/)** · 使用 WebGL 2，无需安装 Vulkan。点击开始，按住鼠标或触屏连续出钩。浏览器存档与桌面版分开保存。

本项目是对 GitHub 用户 [cubk1](https://github.com/cubk1) 先生的[《钓蟹达人》](https://cubk.cn/rust/)的 **Rust + Vulkan 非官方重写版**。

## 环境要求

- Windows 或 Linux，支持 Vulkan 1.3 的显卡及驱动。
- 已安装 Rust 工具链。
- 构建时按顺序查找 `GLSLC` 指定的编译器、`VULKAN_SDK` 下的 `glslc`、`PATH` 中的 `glslc`，任选一种配置即可。
- Linux 编译还需要 `pkg-config` 和 ALSA 开发库（Ubuntu：`libasound2-dev`）。

## 运行

在项目根目录执行：

```bash
cargo run --release --locked
```

直接运行编译好的程序不需要 SDK，仍需系统 Vulkan 运行库和驱动。

## 操作

- 点击标题画面开始，移动鼠标瞄准，左键单击出钩，按住连续出钩，自动收线。
- `A` / `D` 或 `←` / `→` 调整每钩金币，`M` 切换静音，`Esc` 保存并退出。

## 测试

### 浏览器版构建

在项目根目录运行以下命令，再通过本地 HTTP 服务器访问 `http://localhost:8000/`：

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --manifest-path web/Cargo.toml --target wasm32-unknown-unknown --release --target-dir target
mkdir -p target/site
cp web/index.html web/game.js shaders/sprite.* fonts/*txt target/wasm32-unknown-unknown/release/diaoxie_web.wasm target/site/
python3 -m http.server 8000 --directory target/site --bind 127.0.0.1
```

### 原生版测试

运行项目测试：

```bash
cargo test --locked
```

测试通过仅表示自动化测试覆盖到的部分符合预期，不保证所有设备、驱动、系统配置及实际游玩情形均无问题。遇到异常时，可附上系统信息和错误日志反馈。

## 致谢与声明

感谢 cubk1 先生创作《钓蟹达人》。署名表示致谢，不代表原作者认可、授权或维护本重写版。

详见[《企业级防御性说明：蟹事皆有可能》](docs/09.md)。

## 测试与归档文件

1. [测试立项申请](docs/01.md)
2. [测试前置条件确认书](docs/02.md)
3. [测试执行过程纪要](docs/03.md)
4. [测试结果确认书](docs/04.md)
5. [测试结果确认书复核意见](docs/05.md)
6. [资源交接验收单](docs/06.md)
7. [风险与例外登记表](docs/07.md)
8. [归档完成情况说明](docs/08.md)
