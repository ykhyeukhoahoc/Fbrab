use tauri::{WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_notification::NotificationExt;

#[tauri::command]
fn send_native_notification(app: tauri::AppHandle, title: String, body: String) {
    let _ = app.notification()
        .builder()
        .title(title)
        .body(body)
        .show();
}

const ADAPTIVE_SCRIPT: &str = r#"
(function() {
  const TABLET_BREAKPOINT = 720;

  function applyAdaptiveLayout() {
    const isLargeScreen = window.innerWidth >= TABLET_BREAKPOINT;
    const host = window.location.hostname;

    if (isLargeScreen && host === 'm.facebook.com') {
      window.location.replace(window.location.href.replace('m.facebook.com', 'www.facebook.com'));
    } else if (!isLargeScreen && host === 'www.facebook.com') {
      window.location.replace(window.location.href.replace('www.facebook.com', 'm.facebook.com'));
    }
  }

  // Cầu nối theo dõi thông báo mới trên tiêu đề trang (VD: "(1) Facebook") để đẩy ra thông báo Android qua Rust
  let lastCount = 0;
  function checkNotifications() {
    const match = document.title.match(/^\((\d+)\)/);
    const count = match ? parseInt(match[1], 10) : 0;
    if (count > lastCount && window.__TAURI__ && window.__TAURI__.core) {
      window.__TAURI__.core.invoke('send_native_notification', {
        title: 'Fbrab',
        body: 'Bạn có ' + count + ' thông báo hoặc tin nhắn mới.'
      }).catch(() => {});
    }
    lastCount = count;
  }

  // Tối ưu hiển thị và ẩn banner tải app gốc
  const style = document.createElement('style');
  style.innerHTML = `
    * { -webkit-tap-highlight-color: transparent; }
    [data-sigil="m-promo-banner"], #MChromeHeader [data-sigil="install-app-banner"] {
      display: none !important;
    }
  `;

  document.addEventListener('DOMContentLoaded', () => {
    document.head.appendChild(style);
    applyAdaptiveLayout();

    const titleEl = document.querySelector('title');
    if (titleEl) {
      new MutationObserver(checkNotifications).observe(titleEl, { childList: true });
    }
  });

  let resizeTimer;
  window.addEventListener('resize', () => {
    clearTimeout(resizeTimer);
    resizeTimer = setTimeout(applyAdaptiveLayout, 400);
  });
})();
"#;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![send_native_notification])
        .setup(|app| {
            let url = WebviewUrl::External("https://m.facebook.com".parse().unwrap());

            WebviewWindowBuilder::new(app, "main", url)
                .initialization_script(ADAPTIVE_SCRIPT)
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Lỗi khi khởi chạy ứng dụng Fbrab");
}
