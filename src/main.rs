#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use sls::config::{
    config_dir, load_extra_words, AppConfig, Lang, APP_AUTHOR, APP_NAME, APP_ORG, APP_VERSION,
};
use sls::core::bench::run_benchmark;
use sls::core::detector::LanguageDetector;
use sls::core::engine_sm::simulate_zero_switch;

#[cfg(windows)]
mod win32;

#[cfg(windows)]
fn attach_parent_console() {
    extern "system" {
        fn AttachConsole(dwProcessId: u32) -> i32;
    }
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() || args.iter().any(|a| a == "--background") {
        let background = args.iter().any(|a| a == "--background");
        #[cfg(windows)]
        {
            let code = win32::app::run(background);
            std::process::exit(code);
        }
        #[cfg(not(windows))]
        {
            let _ = background;
            eprintln!("{APP_NAME} v{APP_VERSION}: Windows hook mode is only available on Windows.");
            eprintln!("Try: sls --bench   or   sls --sim \"หียำพ\" --lang th");
            std::process::exit(1);
        }
    }

    #[cfg(windows)]
    attach_parent_console();

    let first = args[0].as_str();
    match first {
        "--help" | "-h" => print_help(),
        "--version" | "-v" => {
            println!("{APP_NAME} v{APP_VERSION}");
            println!("Developer: {APP_AUTHOR} — {APP_ORG}");
        }
        "--bench" => {
            let (cfg, _) = AppConfig::load_or_create();
            let report = run_benchmark(&cfg);
            let pct = if report.total > 0 {
                (report.passed as f64 / report.total as f64) * 100.0
            } else {
                0.0
            };
            println!(
                "{APP_NAME} v{APP_VERSION} Benchmark: {}/{} ({:.1}%)",
                report.passed, report.total, pct
            );
            for line in &report.failures {
                println!("  {line}");
            }
            if report.passed != report.total {
                std::process::exit(1);
            }
        }
        "--sim" => {
            let text = args.get(1).map(|s| s.as_str()).unwrap_or("");
            let mut lang = Lang::Th;
            let mut i = 2;
            while i < args.len() {
                if args[i] == "--lang" {
                    if let Some(v) = args.get(i + 1) {
                        lang = if v.eq_ignore_ascii_case("en") {
                            Lang::En
                        } else {
                            Lang::Th
                        };
                        i += 1;
                    }
                }
                i += 1;
            }
            let (cfg, _) = AppConfig::load_or_create();
            let dir = config_dir();
            let mut detector = LanguageDetector::new(&cfg);
            detector.dict.set_user_words(
                load_extra_words(&dir, "user_th.txt", false),
                load_extra_words(&dir, "user_en.txt", true),
            );
            let sim = simulate_zero_switch(&detector, &cfg, text, lang);
            println!("Output   : {}", sim.output);
            println!("End Lang : {}", sim.end_lang.as_upper());
            println!("Leaked   : {}", sim.leaked_sensitive);
            for ev in sim.events {
                println!("  - {ev}");
            }
            if sim.leaked_sensitive {
                std::process::exit(2);
            }
        }
        "--install-startup" => {
            #[cfg(windows)]
            match win32::startup::install() {
                Ok(cmd) => println!("Startup enabled: {cmd}"),
                Err(e) => {
                    eprintln!("Failed to enable startup: {e}");
                    std::process::exit(1);
                }
            }
            #[cfg(not(windows))]
            eprintln!("--install-startup is only supported on Windows.");
        }
        "--uninstall-startup" => {
            #[cfg(windows)]
            match win32::startup::uninstall() {
                Ok(()) => println!("Startup removed."),
                Err(e) => {
                    eprintln!("Failed to remove startup: {e}");
                    std::process::exit(1);
                }
            }
            #[cfg(not(windows))]
            eprintln!("--uninstall-startup is only supported on Windows.");
        }
        "--status" => {
            let dir = config_dir();
            let cfg_path = dir.join("config.toml");
            let cfg = AppConfig::load_or_create().0;
            let det = LanguageDetector::new(&cfg);
            let (tb, tu, eb, eu) = det.dict.stats();
            println!("{APP_NAME} v{APP_VERSION}");
            println!("Developer : {APP_AUTHOR} ({APP_ORG})");
            println!("Config    : {}", cfg_path.display());
            println!("Mode      : {}", cfg.mode.display_th());
            println!(
                "Dict      : TH {} (+{} user) | EN {} (+{} user)",
                tb, tu, eb, eu
            );
            #[cfg(windows)]
            {
                println!(
                    "Running   : {}",
                    if win32::single_instance::is_running() {
                        "yes"
                    } else {
                        "no"
                    }
                );
                match win32::startup::query() {
                    Some(cmd) => println!("Startup   : enabled ({cmd})"),
                    None => println!("Startup   : disabled"),
                }
                println!("UIPI Note : Non-elevated mode cannot inject into Run-as-Administrator windows.");
            }
        }
        "--reload" => {
            #[cfg(windows)]
            if win32::single_instance::signal_reload() {
                println!("Reload signal sent.");
            } else {
                eprintln!("No running instance found.");
                std::process::exit(1);
            }
            #[cfg(not(windows))]
            eprintln!("--reload is only supported on Windows.");
        }
        "--quit" => {
            #[cfg(windows)]
            if win32::single_instance::signal_quit() {
                println!("Quit signal sent.");
            } else {
                eprintln!("No running instance found.");
                std::process::exit(1);
            }
            #[cfg(not(windows))]
            eprintln!("--quit is only supported on Windows.");
        }
        _ => {
            eprintln!("Unknown option: {first}");
            print_help();
            std::process::exit(2);
        }
    }
}

fn print_help() {
    println!("{APP_NAME} v{APP_VERSION} — {APP_AUTHOR} ({APP_ORG})");
    println!();
    println!("Usage:");
    println!("  sls.exe                          Start daemon + System Tray icon");
    println!("  sls.exe --background             Start silently (for Windows Startup)");
    println!("  sls.exe --install-startup        Add to HKCU\\...\\Run");
    println!("  sls.exe --uninstall-startup      Remove from HKCU\\...\\Run");
    println!("  sls.exe --status                 Show running, startup, and config status");
    println!("  sls.exe --bench                  Run built-in accuracy & zero-flash benchmark");
    println!("  sls.exe --sim \"TEXT\" --lang th   Simulate typing char-by-char");
    println!("  sls.exe --reload                 Reload config.toml in running instance");
    println!("  sls.exe --quit                   Quit running instance cleanly");
    println!("  sls.exe --version                Show version and developer info");
}
