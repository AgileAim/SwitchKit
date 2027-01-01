#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

use switchkit_lib::{detect_webview2_version, paths, server};
use tauri::{WebviewUrl, WebviewWindowBuilder};

struct CliArgs {
    web_mode: bool,
    no_open: bool,
    port: u16,
    data_dir: Option<PathBuf>,
}

fn parse_args() -> CliArgs {
    let mut args = std::env::args().skip(1);
    let mut out = CliArgs {
        web_mode: false,
        no_open: false,
        port: 0,
        data_dir: None,
    };

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--web" => out.web_mode = true,
            "--no-open" => out.no_open = true,
            "--port" => {
                if let Some(v) = args.next() {
                    if let Ok(p) = v.parse::<u16>() {
                        out.port = p;
                    }
                }
            }
            "--data-dir" => {
                if let Some(v) = args.next() {
                    out.data_dir = Some(PathBuf::from(v));
                }
            }
            _ => {}
        }
    }
    out
}

fn run_web_loop(rt: &tokio::runtime::Runtime, url: &str, no_open: bool) {
    println!("SwitchKit v2 (web mode) listening at: {url}");
    if !no_open {
        if let Err(e) = open::that(url) {
            eprintln!("未能自动打开默认浏览器 ({e})，请手动访问: {url}");
        }
    }
    rt.block_on(async {
        let _ = tokio::signal::ctrl_c().await;
    });
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let cli = parse_args();
    let data_dir = paths::resolve_data_dir(cli.data_dir);
    let webview2 = detect_webview2_version();

    let use_web = cli.web_mode || webview2.is_none();
    let mode_label = if use_web { "web" } else { "desktop" };

    if !cli.web_mode && webview2.is_none() {
        eprintln!("未检测到 WebView2 Runtime，自动退化为纯浏览器模式。");
    }

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Failed to initialize Tokio runtime");

    let (_addr, url, _server_handle) = rt
        .block_on(server::start_server(
            data_dir.clone(),
            mode_label.to_string(),
            cli.port,
        ))
        .expect("Failed to bind local HTTP server");

    tracing::info!(
        "SwitchKit v2 started | mode={} | url={} | data_dir={}",
        mode_label,
        url,
        data_dir.display()
    );

    if use_web {
        run_web_loop(&rt, &url, cli.no_open);
        return;
    }

    let window_url = format!("{url}/?mode=desktop");
    let parsed_url: tauri::Url = match window_url.parse() {
        Ok(u) => u,
        Err(e) => {
            eprintln!("内部 URL 解析失败 ({e})，自动退化为浏览器模式。");
            run_web_loop(&rt, &url, cli.no_open);
            return;
        }
    };

    let build_res = tauri::Builder::default()
        .setup(move |app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(parsed_url.clone()))
                .title("SwitchKit v2 — 现场交换机调试便携工作台")
                .inner_size(1280.0, 820.0)
                .min_inner_size(900.0, 600.0)
                .center()
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!());

    if let Err(e) = build_res {
        eprintln!("Tauri 桌面窗口启动失败 ({e})，自动退化为纯浏览器模式。");
        run_web_loop(&rt, &url, cli.no_open);
    }
}
