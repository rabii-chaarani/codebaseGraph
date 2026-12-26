use super::RelativeOpen;

pub(super) fn open_flags(options: RelativeOpen) -> libc::c_int {
    let access = if options.directory {
        libc::O_RDONLY | libc::O_DIRECTORY
    } else if options.write {
        libc::O_RDWR
    } else {
        libc::O_RDONLY
    };
    access
        | libc::O_NOFOLLOW
        | libc::O_CLOEXEC
        | libc::O_NONBLOCK
        | if options.create && !options.directory {
            libc::O_CREAT | libc::O_EXCL
        } else {
            0
        }
}
