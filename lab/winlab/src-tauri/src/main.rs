// Пустышка: три способа открыть «карточку» и замер времени.
use std::sync::atomic::{AtomicUsize, Ordering};
use tauri::{webview::NewWindowResponse, AppHandle, WebviewUrl, WebviewWindowBuilder};

static N: AtomicUsize = AtomicUsize::new(0);

#[tauri::command]
fn log(msg: String) {
    println!("LAB {msg}");
}

/// Как сейчас в Adelier: отдельное окно со своей страницей.
#[tauri::command]
fn separate(app: AppHandle) -> Result<(), String> {
    let n = N.fetch_add(1, Ordering::SeqCst);
    WebviewWindowBuilder::new(&app, format!("sep{n}"), WebviewUrl::App("card.html".into()))
        .title(format!("Отдельное окно {n}"))
        .inner_size(420.0, 320.0)
        .build()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![log, separate])
        .setup(|app| {
            let h = app.handle().clone();
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("winlab")
                .inner_size(900.0, 600.0)
                // window.open из главного окна: новое окно Mac, связанное с главным (тот же процесс движка).
                .on_new_window(move |_url, features| {
                    let n = N.fetch_add(1, Ordering::SeqCst);
                    let w = WebviewWindowBuilder::new(&h, format!("child{n}"), WebviewUrl::External("about:blank".parse().unwrap()))
                        .window_features(features)
                        .title(format!("Связанное окно {n}"))
                        .inner_size(420.0, 320.0)
                        .build()
                        .unwrap();
                    NewWindowResponse::Create { window: w }
                })
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("winlab");
}
