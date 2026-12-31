//! Keeps a window off the taskbar and pager. The engine has no setting for it, so
//! this asks the window manager directly. On Wayland there is no such request.
use x11rb::{
    connection::Connection,
    protocol::xproto::{AtomEnum, ClientMessageEvent, ConnectionExt, EventMask, PropMode},
    wrapper::ConnectionExt as _,
};

/// Call with `mapped` false before the window is shown and true after: window managers
/// read the property when a window appears and take messages from then on.
pub fn hide_from_taskbar(window: u32, mapped: bool) {
    if window != 0
        && let Err(e) = request(window, mapped)
    {
        eprintln!("whatsapp: the call window may show in the taskbar: {e}");
    }
}

fn request(window: u32, mapped: bool) -> Result<(), Box<dyn std::error::Error>> {
    let (x, screen) = x11rb::connect(None)?;
    let atom = |name: &str| {
        Ok::<_, Box<dyn std::error::Error>>(x.intern_atom(false, name.as_bytes())?.reply()?.atom)
    };
    let state = atom("_NET_WM_STATE")?;
    let hints = [
        atom("_NET_WM_STATE_SKIP_TASKBAR")?,
        atom("_NET_WM_STATE_SKIP_PAGER")?,
    ];
    if mapped {
        const ADD: u32 = 1;
        const FROM_APPLICATION: u32 = 1;
        let message =
            ClientMessageEvent::new(32, window, state, [ADD, hints[0], hints[1], FROM_APPLICATION, 0]);
        let root = x.setup().roots[screen].root;
        let mask = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
        x.send_event(false, root, mask, message)?.check()?;
    } else {
        x.change_property32(PropMode::APPEND, window, state, AtomEnum::ATOM, &hints)?
            .check()?;
    }
    Ok(())
}
