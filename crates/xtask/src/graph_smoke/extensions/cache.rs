use super::*;
pub(super) fn check(fixture: &Path) -> Result<(), String> {
    let cache = fixture.join("smoke-home/.lbdb/extension/0.19.0/osx_arm64");
    for (extension, digest) in [
        (
            "json",
            "e6482a025de31d662ee4b32a39c991706b8cc3c2ec49673ef5d8ce45cc23ce7a",
        ),
        (
            "fts",
            "83ae4be9fa718577ca971f27ff890b3aea5789c9dd908784e28f52917febbfdb",
        ),
    ] {
        let path = cache
            .join(extension)
            .join(format!("lib{extension}.lbug_extension"));
        if sha256_file(&path)? != digest {
            return Err(format!(
                "installed smoke did not seed the official {extension} bytes"
            ));
        }
    }
    Ok(())
}
