//! X11 : `_NET_CLIENT_LIST_STACKING` + géométrie traduite dans le repère racine.

use std::fmt::Display;

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{Atom, AtomEnum, ConnectionExt, Window};
use x11rb::rust_connection::RustConnection;

use super::NativeWindow;
use crate::application::error::{AppError, AppResult};
use crate::domain::capture::WindowInfo;
use crate::domain::geometry::Rect;

fn x11<E: Display>(error: E) -> AppError {
    AppError::Window(format!("X11 : {error}"))
}

struct Atoms {
    client_list: Atom,
    name: Atom,
    utf8: Atom,
    pid: Atom,
    state: Atom,
    hidden: Atom,
}

fn intern(conn: &RustConnection, name: &[u8]) -> AppResult<Atom> {
    Ok(conn.intern_atom(false, name).map_err(x11)?.reply().map_err(x11)?.atom)
}

fn property32(conn: &RustConnection, window: Window, property: Atom, kind: AtomEnum) -> Vec<u32> {
    conn.get_property(false, window, property, kind, 0, 4096)
        .ok()
        .and_then(|cookie| cookie.reply().ok())
        .and_then(|reply| reply.value32().map(Iterator::collect))
        .unwrap_or_default()
}

fn title(conn: &RustConnection, window: Window, atoms: &Atoms) -> String {
    let read = |property: Atom, kind: Atom| {
        conn.get_property(false, window, property, kind, 0, 1024)
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .map(|reply| String::from_utf8_lossy(&reply.value).into_owned())
            .filter(|text| !text.is_empty())
    };
    read(atoms.name, atoms.utf8)
        .or_else(|| read(AtomEnum::WM_NAME.into(), AtomEnum::STRING.into()))
        .unwrap_or_default()
}

fn describe(conn: &RustConnection, root: Window, window: Window, atoms: &Atoms) -> Option<NativeWindow> {
    if property32(conn, window, atoms.state, AtomEnum::ATOM).contains(&atoms.hidden) {
        return None;
    }
    let geometry = conn.get_geometry(window).ok()?.reply().ok()?;
    let origin = conn.translate_coordinates(window, root, 0, 0).ok()?.reply().ok()?;
    Some(NativeWindow {
        info: WindowInfo {
            id: window.to_string(),
            title: title(conn, window, atoms),
            bounds: Rect {
                x: i32::from(origin.dst_x),
                y: i32::from(origin.dst_y),
                width: u32::from(geometry.width),
                height: u32::from(geometry.height),
            },
        },
        pid: property32(conn, window, atoms.pid, AtomEnum::CARDINAL).first().copied(),
    })
}

pub fn list_windows() -> AppResult<Vec<NativeWindow>> {
    let (conn, screen) = x11rb::connect(None).map_err(x11)?;
    let root = conn.setup().roots.get(screen).ok_or_else(|| x11("écran racine introuvable"))?.root;
    let atoms = Atoms {
        client_list: intern(&conn, b"_NET_CLIENT_LIST_STACKING")?,
        name: intern(&conn, b"_NET_WM_NAME")?,
        utf8: intern(&conn, b"UTF8_STRING")?,
        pid: intern(&conn, b"_NET_WM_PID")?,
        state: intern(&conn, b"_NET_WM_STATE")?,
        hidden: intern(&conn, b"_NET_WM_STATE_HIDDEN")?,
    };
    let stacking = property32(&conn, root, atoms.client_list, AtomEnum::WINDOW);
    Ok(stacking.iter().rev().filter_map(|w| describe(&conn, root, *w, &atoms)).collect())
}
