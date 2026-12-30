//! Native tests execute a captured CLI outside Cargo's output directory.
use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub fn path() -> PathBuf {
    // Keep the fixture available through every child and retry in this test.
    thread_local! {
        static FIXTURE: Fixture = {
            let cli = std::env::var_os("CARGO_BIN_EXE_codebase-graph")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_codebase-graph")));
            Fixture::place(&cli).unwrap()
        };
    }
    FIXTURE.with(|fixture| fixture.path.clone())
}

struct Fixture {
    path: PathBuf,
    owned: bool,
}

impl Fixture {
    fn place(cli: &Path) -> io::Result<Self> {
        let exe = std::env::current_exe()?.canonicalize()?;
        let deps = cli.canonicalize()?.parent().unwrap().join("deps");
        if exe.parent() == Some(&deps) {
            return Ok(Self {
                path: exe,
                owned: false,
            });
        }
        fs::create_dir_all(&deps)?;
        if deps.canonicalize()? != deps {
            return Err(io::Error::other("redirected fixture directory"));
        }
        Self::copy_into(&exe, &deps)
    }

    fn copy_into(exe: &Path, deps: &Path) -> io::Result<Self> {
        let mut nonce = [0u8; 8];
        getrandom::fill(&mut nonce).unwrap();
        let path = deps.join(format!(
            "{}-{}{}",
            exe.file_stem().unwrap().to_string_lossy(),
            u64::from_ne_bytes(nonce),
            std::env::consts::EXE_SUFFIX
        ));
        // The runner's temp directory may be on a different volume.
        let mut input = fs::File::open(exe)?;
        let mut output = fs::File::create_new(&path)?;
        let fixture = Self { path, owned: true };
        io::copy(&mut input, &mut output)?;
        output.set_permissions(input.metadata()?.permissions())?;
        Ok(fixture)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        if self.owned {
            let _ = fs::remove_file(&self.path);
        }
    }
}

#[test]
fn captured_fixture_is_scoped_to_cli_and_preserves_neighbors() {
    let root = std::env::temp_dir().join(format!("phase-copy-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let cli = root.join("cli");
    fs::write(&cli, b"cli").unwrap();
    let deps = root.join("deps");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&root, &deps).unwrap();
        assert!(Fixture::place(&cli).is_err());
        fs::remove_file(&deps).unwrap();
    }
    let fixture = Fixture::place(&cli).unwrap();
    let path = fixture.path.clone();
    assert_eq!(path.parent().unwrap(), deps.canonicalize().unwrap());
    assert_eq!(
        path.metadata().unwrap().len(),
        std::env::current_exe().unwrap().metadata().unwrap().len()
    );
    drop(fixture);
    assert!(!path.exists());
    assert_eq!(fs::read(&cli).unwrap(), b"cli");
    fs::remove_dir_all(root).unwrap();
}
