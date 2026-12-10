# AGIS 农业工作台 · Windows 桌面客户端

把你的网页 `https://szaffc-portal.app.workbuddy.host/#/workbench` 装进一个原生 Windows 窗口里，外观和飞书、钉钉、豆包一致：没有地址栏、没有菜单栏，只有标题栏和最小化/最大化/关闭。

**核心特点**

- 启动即最大化，页面铺满窗口
- 外壳里不打包任何页面，**每次启动都从服务器拉最新页面**，改版只需覆盖服务器上的文件，不用重新发安装包
- 安装包约 10MB（复用系统自带 WebView2，不内置 Chromium）
- 默认按当前用户安装，不需要管理员权限

## 目录结构

```
workbench-client/
├─ src-tauri/
│  ├─ src/main.rs            # 窗口创建、启动时强制拉新页面、F5 刷新
│  ├─ tauri.conf.json        # 应用名、安装包、图标、WebView2 引导安装
│  ├─ Cargo.toml             # Rust 依赖
│  ├─ capabilities/default.json
│  └─ icons/                 # 你的 AGIS logo 生成的全套图标
├─ .github/workflows/build-windows.yml   # 云端自动出 Windows 安装包
├─ build-windows.ps1         # 在一台 Windows 机器上本地一键打包
├─ tools/make-icons.py       # 换 logo 后重新生成图标
└─ package.json
```

## 出包方式一：GitHub Actions 自动打（推荐，本机不用装 Rust）

1. 在 GitHub 新建一个空仓库，把 `workbench-client` 目录整体推上去：

```bash
cd workbench-client
git init && git add -A && git commit -m "AGIS workbench client"
git branch -M main
git remote add origin https://github.com/<你的账号>/<仓库名>.git
git push -u origin main
```

2. 打开仓库的 **Actions** 页，`Build Windows Client` 会自动跑（约 5–8 分钟）。
3. 跑完后在该次运行的 **Artifacts → AGIS-workbench-windows** 里下载 zip，解压得到
   `AGIS工作台_1.0.0_x64-setup.exe`。双击安装即可。
4. 想留正式版本：`git tag v1.0.0 && git push origin v1.0.0`，会在 Releases 里自动挂出安装包。

## 出包方式二：找一台 Windows 机器本地打

把目录拷到 Windows 上，右键 `build-windows.ps1` → 用 PowerShell 运行。脚本会自动装 Rust（如果没有）、装依赖、编译，产物在：

```
src-tauri\target\release\bundle\nsis\AGIS工作台_1.0.0_x64-setup.exe
```

## 更新怎么生效

外壳里没有任何写死的页面，窗口地址在 `main.rs` 的 `APP_BASE` / `APP_QUERY` / `APP_ROUTE`：

```rust
const APP_BASE: &str = "https://szaffc-portal.app.workbuddy.host/";
const APP_QUERY: &str = "sharecode=ZGDTBTFKYV";
const APP_ROUTE: &str = "";
```

启动时会拼成 `https://.../?sharecode=<分享码>&__r=<毫秒时间戳>` 再打开，**时间戳每次不同，WebView2 无法命中磁盘缓存，必然回源取最新 HTML**。所以你平时改页面：

1. 把新的页面文件传到服务器原路径覆盖；
2. 用户下次打开客户端（或按 F5 / Ctrl+R）就是新版。

不需要重新打包、不需要重新安装，登录状态也不会被清掉。

> 建议顺手在服务器上给 HTML 加 `Cache-Control: no-cache`，让前端自己加载的 js/css 也及时更新（文件名带 hash 的话可以不管）。

## 要改的地方

| 想改什么 | 改哪里 |
|---|---|
| 窗口标题（任务栏名字） | `src-tauri/src/main.rs` 的 `.title("AGIS 农业工作台")` |
| 安装后显示的名字 | `src-tauri/tauri.conf.json` 的 `productName` |
| 页面地址 | `src-tauri/src/main.rs` 的 `APP_BASE`、`APP_QUERY`、`APP_ROUTE` |
| 要不要真全屏（连标题栏都没有） | `main.rs` 里 `maximized(true)` 换成 `fullscreen(true)` |
| 启动窗口大小 | `main.rs` 的 `.inner_size(1440.0, 900.0)` |
| 图标 | 替换 `src-tauri/icons/source-logo.png` 后跑 `python3 tools/make-icons.py` |
| 版本号 | `tauri.conf.json` 和 `Cargo.toml` 的 `version` 同步改 |

## 常见问题

**第一次打开白屏 / 转圈很久**：机器没有 WebView2 时会先静默安装运行时，装完自动打开。Win10 1803+ 和 Win11 一般已自带。

**要不要重新登录**：要一次。WebView2 的 Cookie 是独立存储，和 Edge/Chrome 里已登录的账号不通用，属于预期行为。

**站点返回 403**：先用浏览器确认这个地址在无痕窗口里能不能打开。如果站点有 IP 白名单或需要内网/VPN，客户端也必须处在同样的网络环境。

**能装到 Win7 吗**：不能。WebView2 支持的底线是 Win10 1803。

**以后想加托盘图标、开机自启、自动更新提示**：都在这个 Tauri 工程里加，属于同一套代码，不用换框架。
