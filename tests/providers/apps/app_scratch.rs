// Appended only to the disposable guest copy. This tests a volatile tmpfs
// ceiling. Keeping a charged volume across a container stop is a separate test.
mod scratch_fixture {
    use super::*;
    const MIB: usize = 1 << 20;

    fn create(path: &Path, byte: u8, count: usize) -> Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)?;
        let chunk = [byte; 65536];
        for _ in 0..count * MIB / chunk.len() {
            file.write_all(&chunk)?;
        }
        file.sync_all()
    }

    fn verify(path: &Path, byte: u8, count: usize) -> Result<()> {
        let mut file = read_file(path)?;
        if file.metadata()?.len() != (count * MIB) as u64 {
            return Err(invalid());
        }
        let mut chunk = [0; 65536];
        for _ in 0..count * MIB / chunk.len() {
            file.read_exact(&mut chunk)?;
            if chunk.iter().any(|x| *x != byte) {
                return Err(io::Error::other("scratch contents changed"));
            }
        }
        Ok(())
    }

    fn overflow(path: &Path) -> Result<()> {
        let mut file = OpenOptions::new().append(true).open(path)?;
        match file.write(&[1]) {
            Err(error) if error.kind() == ErrorKind::StorageFull => Ok(()),
            _ => Err(io::Error::other("expected ENOSPC for one extra byte")),
        }
    }

    pub(super) fn test(fill: bool) -> Result<()> {
        // Require the fixture's isolated mount before attempting any writes.
        let mounts = fs::read_to_string("/proc/self/mountinfo")?;
        if !mounts.lines().any(|line| {
            line.split_ascii_whitespace().nth(4) == Some("/work")
                && line.contains(" - tmpfs ")
                && line.split([',', ' ']).any(|s| s == "size=8192k")
        }) {
            return Err(io::Error::other("missing 8 MiB test tmpfs"));
        }
        let first = Path::new("/work/first");
        let second = Path::new("/work/second");
        if fill {
            if fs::read_dir("/work")?.next().is_some() {
                return Err(invalid());
            }
            create(first, 0x53, 3)?;
            create(second, 0xa1, 5)?;
        }
        overflow(first)?;
        verify(first, 0x53, 3)?;
        verify(second, 0xa1, 5)?;
        if !fill {
            fs::remove_file(second)?;
            create(second, 0x35, 5)?;
            overflow(second)?;
            verify(first, 0x53, 3)?;
            verify(second, 0x35, 5)?;
        }
        Ok(())
    }
}
