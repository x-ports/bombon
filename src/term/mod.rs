use std::os::raw::{c_int, c_ulong, c_ushort};

#[repr(C)]
struct Winsize {
    ws_row: c_ushort,
    ws_col: c_ushort,
    ws_xpixel: c_ushort,
    ws_ypixel: c_ushort,
}

unsafe extern "C" {
    fn isatty(fd: c_int) -> c_int;
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
}

const TIOCGWINSZ: c_ulong = 0x5413;

pub fn is_tty_fd(fd: i32) -> bool {
    unsafe { isatty(fd) != 0 }
}

pub fn stdout_is_tty() -> bool {
    is_tty_fd(1)
}

pub fn terminal_width() -> usize {
    if let Ok(file) = std::fs::File::open("/dev/tty") {
        use std::os::unix::io::AsRawFd;
        let mut ws = Winsize {
            ws_row: 0,
            ws_col: 0,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        let rc = unsafe { ioctl(file.as_raw_fd(), TIOCGWINSZ, &mut ws) };
        if rc == 0 && ws.ws_col > 0 {
            return ws.ws_col as usize;
        }
    }
    if let Ok(cols) = std::env::var("COLUMNS")
        && let Ok(n) = cols.parse::<usize>()
        && n > 0
    {
        return n;
    }
    80
}
