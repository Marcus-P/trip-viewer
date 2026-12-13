// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    #[cfg(target_os = "linux")]
    tripviewer_lib::linux_media_env::prepare();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args
        .first()
        .is_some_and(|arg| arg == "--prepare-archive-relocation")
    {
        if args.len() != 3 {
            eprintln!("Usage: --prepare-archive-relocation SOURCE_ROOT TARGET_ROOT");
            std::process::exit(2);
        }
        match tripviewer_lib::relocation::prepare(
            std::path::Path::new(&args[1]),
            std::path::Path::new(&args[2]),
        ) {
            Ok(report) => println!("{}", serde_json::to_string_pretty(&report).unwrap()),
            Err(error) => {
                eprintln!("Preparation stopped; source archive retained: {error}");
                std::process::exit(1);
            }
        }
        return;
    }
    tripviewer_lib::run()
}
