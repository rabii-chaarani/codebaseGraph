use std::path::Path;

pub(super) fn root(path: &Path) -> Option<&Path> {
    let staging = if path
        .file_name()
        .is_some_and(|name| name == "native-staging")
    {
        path
    } else {
        path.parent().filter(|path| {
            path.file_name()
                .is_some_and(|name| name == "native-staging")
        })?
    };
    staging.parent().filter(|path| {
        path.file_name()
            .is_some_and(|name| name == ".codebaseGraph")
    })
}
