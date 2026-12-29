//! Postorder entries are grouped by parent. Each directory index points to
//! length-prefixed JSON pages, so opening page N never reads pages 1..N-1.
use super::{js, uuid};
use std::{
    fs,
    io::{self, BufWriter, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};
use storage_core::Row;

const PAGE: usize = 100;
#[derive(Default)]
struct Directory {
    rows: Vec<String>,
    offsets: Vec<u64>,
    count: usize,
}

pub struct Writer {
    path: PathBuf,
    file: BufWriter<fs::File>,
    offset: u64,
    levels: Vec<Directory>,
}
impl Drop for Writer {
    fn drop(&mut self) {
        // Only this invocation's create_new scratch file is ever unlinked.
        if !self.path.as_os_str().is_empty() {
            let _ = fs::remove_file(&self.path);
        }
    }
}
impl Writer {
    pub fn new(dir: &Path) -> io::Result<Self> {
        let path = dir.join(format!(".{}.pages", uuid()?));
        let file = fs::File::create_new(&path)?;
        let mut w = Self {
            path,
            file: BufWriter::new(file),
            offset: 12,
            levels: Vec::new(),
        };
        w.file.write_all(b"MSW1\0\0\0\0\0\0\0\0")?;
        Ok(w)
    }
    fn block(&mut self, json: &str) -> io::Result<u64> {
        let start = self.offset;
        let len = u32::try_from(json.len()).map_err(io::Error::other)?;
        self.file.write_all(&len.to_le_bytes())?;
        self.file.write_all(json.as_bytes())?;
        self.offset += 4 + len as u64;
        Ok(start)
    }
    fn flush_page(&mut self, depth: usize) -> io::Result<()> {
        if self.levels[depth].rows.is_empty() {
            return Ok(());
        }
        let page = format!("[{}]", self.levels[depth].rows.join(","));
        let offset = self.block(&page)?;
        let level = &mut self.levels[depth];
        level.offsets.push(offset);
        level.rows.clear();
        Ok(())
    }
    fn index(&mut self, depth: usize) -> io::Result<u64> {
        if depth >= self.levels.len() || self.levels[depth].count == 0 {
            return Ok(0);
        }
        self.flush_page(depth)?;
        let level = std::mem::take(&mut self.levels[depth]);
        self.block(&format!(
            r#"{{"count":{},"pages":{:?}}}"#,
            level.count, level.offsets
        ))
    }
    pub fn push(&mut self, depth: usize, r: &Row) -> io::Result<()> {
        let child = self.index(depth + 1)?;
        if self.levels.len() <= depth {
            self.levels.resize_with(depth + 1, Directory::default)
        }
        let (dev, ino) = r.identity.unwrap_or_default();
        let sizes = r.size.map_or("null,null".into(), |s| {
            format!("{},{}", s.allocated, s.logical)
        });
        let reason = r.reason.map(js).unwrap_or_else(|| "null".into());
        let level = &mut self.levels[depth];
        level.rows.push(format!(
            r#"[{},{sizes},{child},{dev},{ino},{reason},{},{}]"#,
            js(&r.path),
            r.directory,
            r.errors
        ));
        level.count += 1;
        if level.rows.len() == PAGE {
            self.flush_page(depth)?
        }
        Ok(())
    }
    pub fn finish(mut self, dir: &Path) -> io::Result<()> {
        let root = self.index(0)?;
        self.file.seek(SeekFrom::Start(4))?;
        self.file.write_all(&root.to_le_bytes())?;
        self.file.flush()?;
        self.file.get_ref().sync_all()?;
        fs::rename(&self.path, dir.join("details.msw"))?;
        self.path.clear();
        Ok(())
    }
}
