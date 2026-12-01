use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Once;

static ARMED: Once = Once::new();
pub static LIVE: AtomicBool = AtomicBool::new(false);

pub fn arm() {
    ARMED.call_once(|| {
        #[cfg(windows)]
        enable_colour();
        install_ctrl_c();
    });
}

#[cfg(windows)]
fn enable_colour() {
    use windows_sys::Win32::System::Console::{
        GetStdHandle, SetConsoleMode, ENABLE_VIRTUAL_TERMINAL_PROCESSING, STD_OUTPUT_HANDLE,
    };
    unsafe {
        let handle = GetStdHandle(STD_OUTPUT_HANDLE);
        SetConsoleMode(handle, ENABLE_VIRTUAL_TERMINAL_PROCESSING);
    }
}

fn install_ctrl_c() {
    #[cfg(unix)]
    {
        let handler: libc::sighandler_t = farewell as extern "C" fn() as libc::sighandler_t;
        unsafe {
            libc::signal(libc::SIGINT, handler);
        }
    }
}

pub extern "C" fn farewell() {
    clear_live();
    println!();
    crate::support::log::lr("Script stopped by user");
    std::process::exit(0);
}

pub fn clear_live() {
    if LIVE.swap(false, Ordering::SeqCst) {
        print!("\r\x1b[2K");
        let _ = std::io::stdout().flush();
    }
}

pub fn status(message: &str) {
    clear_live();
    LIVE.store(true, Ordering::SeqCst);
    print!(
        "\r\x1b[2K{}{}{}",
        crate::support::log::format::Y,
        message,
        crate::support::log::format::RESET
    );
    let _ = std::io::stdout().flush();
}
