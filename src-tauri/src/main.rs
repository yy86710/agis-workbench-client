// AGIS 农业工作台 —— Windows 桌面客户端外壳
// 不内嵌任何页面：窗口直接加载远程站点，更新只需替换服务器上的页面文件。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{WebviewUrl, WebviewWindowBuilder};

/// 站点根地址、入口查询串（分享码）与 hash 路由
const APP_BASE: &str = "https://szaffc-portal.app.workbuddy.host/";
const APP_QUERY: &str = "sharecode=ZGDTBTFKYV";
const APP_ROUTE: &str = "";

/// 每次启动都带一个毫秒时间戳参数，强制 WebView2 回源拉取最新 HTML，
/// 不会命中磁盘缓存；服务器上的页面一改，客户端下次打开就是新版。
fn fresh_url() -> String {
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("{}?{}&__r={}{}", APP_BASE, APP_QUERY, ts, APP_ROUTE)
}

/// F5 / Ctrl+R 刷新时同样带上时间戳，手动刷新也能立刻拿到最新页面。
const RELOAD_SCRIPT: &str = r#"
(function () {
  if (window.__agisReloadBound) return;
  window.__agisReloadBound = true;
  document.addEventListener('keydown', function (e) {
    var hit = e.key === 'F5' || ((e.ctrlKey || e.metaKey) && (e.key === 'r' || e.key === 'R'));
    if (!hit) return;
    e.preventDefault();
    try {
      var u = new URL(location.href);
      u.searchParams.set('__r', Date.now());
      location.replace(u.toString());
    } catch (err) {
      location.reload();
    }
  }, true);
})();
"#;

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let url: tauri::Url = fresh_url().parse().expect("APP_BASE 不是合法 URL");

            let _window = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                // 窗口标题：任务栏与 Alt+Tab 里显示的名字
                .title("AGIS 农业工作台")
                .inner_size(1440.0, 900.0)
                .min_inner_size(1024.0, 680.0)
                // 启动即最大化，页面铺满整个窗口
                .maximized(true)
                .resizable(true)
                .initialization_script(RELOAD_SCRIPT)
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("AGIS 工作台启动失败");
}
