use std::path::PathBuf;

fn main() {
    let mut args = std::env::args_os().skip(1);
    let source_root = args.next().map(PathBuf::from).unwrap_or_else(|| usage());
    let manifest_path = args.next().map(PathBuf::from).unwrap_or_else(|| usage());
    let output_dir = args.next().map(PathBuf::from).unwrap_or_else(|| usage());
    if args.next().is_some() {
        usage();
    }
    let manifest: Vec<serde_json::Value> = serde_json::from_slice(
        &std::fs::read(&manifest_path).unwrap_or_else(|e| fail(&e.to_string())),
    )
    .unwrap_or_else(|e| fail(&e.to_string()));
    let outputs = rossi_source_extract::extract_manifest(&source_root, &manifest, &output_dir)
        .unwrap_or_else(|e| fail(&e));
    println!("generated {} selected source files", outputs.len());
}

fn usage() -> ! {
    eprintln!("usage: wulfperl-extract <mimageviewer-source-root> <manifest.json> <output-dir>");
    std::process::exit(2);
}

fn fail(message: &str) -> ! {
    eprintln!("wulfperl-extract: {message}");
    std::process::exit(1);
}
