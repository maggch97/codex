use codex_apply_patch::{Hunk, parse_patch};
use std::io::{self, Read, Write};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args_os().nth(1).as_deref() != Some(std::ffi::OsStr::new("--list-paths")) {
        codex_apply_patch::main()
    }
    // 文件清单与执行走同一个解析器。改名会改动两处，不能只取 Hunk::path()。
    let mut patch = String::new();
    io::stdin().read_to_string(&mut patch)?;
    let parsed = parse_patch(&patch)?;
    let mut out = io::stdout().lock();
    let mut emit = |path: &Path| -> io::Result<()> {
        let s = path.to_str().filter(|s| !s.is_empty() && !s.contains('\0'))
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid patch path"))?;
        out.write_all(s.as_bytes())?;
        out.write_all(&[0])
    };
    for hunk in parsed.hunks {
        match hunk {
            Hunk::AddFile { path, .. } | Hunk::DeleteFile { path } => emit(&path)?,
            Hunk::UpdateFile { path, move_path, .. } => {
                emit(&path)?;
                if let Some(dest) = move_path {
                    emit(&dest)?;
                }
            }
        }
    }
    Ok(())
}
