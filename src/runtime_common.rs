//! Shared runtime logic used by both the Windows (`runtime.rs`) and Linux
//! (`linux_runtime.rs`) entry points.

use crate::data::LIST;
use crate::draw::{console_clip, NavTarget};
use crate::settings::{self, Corner, Preferences};
use crate::state::{self, Progress, COUNT};
use crate::theme_store::Themes;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

// Import slot RVAs in the title PE image (libHttpClient.GDK.dll thunks).
pub const SLOT_SET_BODY_BYTES: usize = 0x6794070;
pub const SLOT_SET_BODY_STRING: usize = 0x6794078;
// Exports of libHttpClient.GDK.dll.
pub const RVA_SET_BODY_BYTES: usize = 0x2d10;
pub const RVA_SET_BODY_STRING: usize = 0x5c00;

static BODY_BYTES_CALLS: AtomicUsize = AtomicUsize::new(0);
static BODY_STRING_CALLS: AtomicUsize = AtomicUsize::new(0);
static PROGRESS_BODIES: AtomicUsize = AtomicUsize::new(0);
static VALID_EVENTS: AtomicUsize = AtomicUsize::new(0);
static UNPARSED_BODIES: AtomicUsize = AtomicUsize::new(0);

pub fn record_body_bytes_call() {
    BODY_BYTES_CALLS.fetch_add(1, Ordering::Relaxed);
}

pub fn record_body_string_call() {
    BODY_STRING_CALLS.fetch_add(1, Ordering::Relaxed);
}

pub fn capture_stats() -> [usize; 5] {
    [
        &BODY_BYTES_CALLS,
        &BODY_STRING_CALLS,
        &PROGRESS_BODIES,
        &VALID_EVENTS,
        &UNPARSED_BODIES,
    ]
    .map(|v| v.load(Ordering::Relaxed))
}

pub fn format_capture_stats(stats: [usize; 5]) -> String {
    format!(
        "capture stats: bytes_calls={} string_calls={} progress_bodies={} valid_events={} unparsed_bodies={}",
        stats[0], stats[1], stats[2], stats[3], stats[4]
    )
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Parses an HTTP request body for achievement `progressUpdate` events and
/// forwards valid `(id, percent)` updates to `tx`.
pub fn on_body(b: &[u8], tx: Option<&Mutex<Sender<(u32, u32)>>>) {
    if b.len() > 64 * 1024 || !b.windows(14).any(|w| w == b"progressUpdate") {
        return;
    }
    PROGRESS_BODIES.fetch_add(1, Ordering::Relaxed);
    let updates = std::str::from_utf8(b)
        .map(state::parse_update)
        .unwrap_or_default();
    if updates.is_empty() {
        UNPARSED_BODIES.fetch_add(1, Ordering::Relaxed);
    }
    if let Some(tx) = tx {
        for u in updates {
            if tx.lock().is_ok_and(|t| t.send(u).is_ok()) {
                VALID_EVENTS.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
}

/// Loads progress without treating an unreadable file as empty.
/// Returns (progress, first_run, unread).
pub fn load_progress(
    path: &Path,
    log: impl Fn(&str),
) -> (Progress, bool, bool) {
    let first_run = !path.exists();

    match Progress::load(path) {
        Ok(p) => (p, first_run, false),
        Err(e) => {
            log(&format!(
                "progress unreadable: {e}; file kept, merged before the next save"
            ));
            (Progress::new(), false, true)
        }
    }
}

/// Preserves unread progress and atomically saves the merged state.
pub fn save_progress_atomic(
    path: &Path,
    progress: &mut Progress,
    unread: &mut bool,
) -> std::io::Result<()> {
    progress.save(path, unread)
}

/// Drains pending `(id, pct)` achievement events from `rx`, applies them to
/// `progress`, logs state transitions, and returns `(changed, newly_queued)`.
pub fn drain_progress_events(
    rx: &Receiver<(u32, u32)>,
    progress: &mut Progress,
    notifications: bool,
    log: impl Fn(&str),
) -> (bool, Vec<(usize, bool)>) {
    let mut changed = false;
    let mut queued = Vec::new();
    while let Ok((id, pct)) = rx.try_recv() {
        if !(1..=COUNT as u32).contains(&id) {
            continue;
        }
        let before = progress.items.get(id as usize - 1).copied();
        let newly = progress.apply(id, pct, now_secs());
        let updated = progress.items.get(id as usize - 1).copied() != before;
        changed |= updated;
        if updated {
            log(&format!("achievement event: id={id} percent={pct}"));
        }
        if newly {
            log(&format!(
                "unlocked id={id}; first observed locally (new vs historical not distinguishable)"
            ));
            if notifications {
                queued.push((id as usize - 1, false));
            }
        }
    }
    (changed, queued)
}

/// Builds the 18-entry UI key state vector shared by Windows and Linux input paths.
pub fn build_ui_keys(
    ctrl: bool,
    shift: bool,
    alt: bool,
    win: bool,
    key: impl Fn(i32) -> bool,
) -> [bool; 18] {
    [
        ctrl && shift && !alt && !win && key(0x77),
        key(0x21),
        key(0x22),
        ctrl && shift && alt && key(0x54),
        ctrl && !shift && !alt && !win && key(0x7b),
        !ctrl && !shift && !alt && !win && key(0x77),
        !ctrl && !shift && !alt && !win && key(0x78),
        ctrl && !shift && !alt && !win && key(0x77),
        key(0x75),
        key(0x26),
        key(0x28),
        key(0x25),
        key(0x27),
        !alt && key(0x0d),
        !alt && key(0x09),
        ctrl && shift && alt && !win && key(0x77),
        key(0x1b),
        key(0x08),
    ]
}

/// Maps a redesigned pause-page settings row to its `(page, row)` pair in
/// `Preferences::change_page`.
pub fn pause_setting_mapping(row: usize) -> Option<(usize, usize)> {
    Some(match row {
        6 => (1, 6),
        7 => (2, 0),
        8 => (2, 1),
        9 => (2, 2),
        10 => (2, 4),
        11 => (2, 5),
        12 => (2, 6),
        13 => (2, 7),
        15 => (3, 5),
        18 => (3, 7),
        _ => return None,
    })
}

/// Resolves the console notification variant name for an achievement unlock or preview.
pub fn toast_variant_for(id: usize, preview: bool, prefs: &Preferences) -> Option<&'static str> {
    if preview {
        prefs.preview_variant()
    } else {
        LIST.get(id)
            .and_then(|a| console_clip::unlock_variant(prefs.effective_notification(), a.1))
    }
}

/// Attempts to apply a captured keyboard chord to the requested binding slot
/// (`0` = hub shortcut, `1` = achievements key, `2` = settings key).
/// Leaves `prefs` unchanged and returns `false` if the result conflicts.
pub fn apply_key_binding(prefs: &mut Preferences, slot: usize, code: usize) -> bool {
    let mut next = *prefs;
    match slot {
        1 => next.achievements_key = code,
        2 => next.settings_key = code,
        _ => next.shortcut = code,
    }
    if next.shortcuts_valid() {
        *prefs = next;
        true
    } else {
        false
    }
}

/// Attempts to apply a captured gamepad chord to the requested binding slot
/// (`0` = hub button, `1` = achievements button, `2` = settings button).
/// Leaves `prefs` unchanged and returns `false` if the result conflicts.
pub fn apply_pad_binding(prefs: &mut Preferences, slot: usize, mask: u16) -> bool {
    let mut next = *prefs;
    match slot {
        1 => next.achievements_pad = mask,
        2 => next.settings_pad = mask,
        _ => next.controller = mask,
    }
    if next.shortcuts_valid() {
        *prefs = next;
        true
    } else {
        false
    }
}

/// Returns whether `code` is valid for the given capture slot (`0` = hub shortcut,
/// non-zero = tab shortcut).
pub fn is_valid_capture_key(slot: usize, code: usize) -> bool {
    if slot != 0 {
        settings::valid_settings_key(code)
    } else {
        settings::valid_shortcut(code)
    }
}

/// Applies a theme selection or interface reset row and persists the selected theme.
pub fn apply_theme_setting(
    row: usize,
    dir: i32,
    prefs: &mut Preferences,
    themes: &mut Themes,
) -> bool {
    if row == settings::THEME_ROW {
        themes.step(dir);
    } else {
        themes.select(None);
        prefs.change_page(3, row, dir);
    }
    settings::save_theme(themes.selection())
}

/// Resolves a sidebar/hub/settings navigation target and updates view flags when
/// the active view or settings page changes. Returns `Some(next_tab)` on change.
pub fn apply_nav_target(
    current: usize,
    target: NavTarget,
    hub_open: &mut bool,
    settings_open: &mut bool,
    settings_page: &mut usize,
    settings_row: &mut usize,
) -> Option<usize> {
    let next = target.resolve(current);
    if next != current || (next == 2 && *settings_page != settings::ROOT) {
        *hub_open = next == 1;
        *settings_open = next == 2;
        *settings_page = settings::ROOT;
        *settings_row = 0;
        Some(next)
    } else {
        None
    }
}

/// Steps back one level in the sidebar settings menu.
pub fn settings_back(settings_open: &mut bool, settings_page: &mut usize, settings_row: &mut usize) {
    if *settings_page == settings::ROOT {
        *settings_open = false;
        *settings_row = 0;
    } else {
        *settings_row = *settings_page - 1;
        *settings_page = settings::ROOT;
    }
}

/// Moves the selected row up or down within `settings_page`, wrapping around.
pub fn settings_move_row(settings_page: usize, settings_row: &mut usize, down: bool) {
    let n = settings::page_rows(settings_page);
    *settings_row = if down {
        (*settings_row + 1) % n
    } else {
        (*settings_row + n - 1) % n
    };
}

/// Computes the top-left coordinate of a `w` x `h` toast inside `(left, top, right, bottom)`
/// inset by `margin` from the requested `corner`, clamped to stay inside the area.
#[allow(clippy::too_many_arguments)]
pub fn toast_origin(
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    w: i32,
    h: i32,
    margin: i32,
    corner: Corner,
) -> (i32, i32) {
    let is_right = matches!(corner, Corner::TopRight | Corner::BottomRight);
    let is_bottom = matches!(
        corner,
        Corner::BottomLeft | Corner::BottomRight | Corner::BottomCenter
    );
    let x = if matches!(corner, Corner::TopCenter | Corner::BottomCenter) {
        left + (right - left - w) / 2
    } else if is_right {
        (right - w - margin).max(left)
    } else {
        (left + margin).min(right - w)
    };
    let y = if is_bottom {
        (bottom - h - margin).max(top)
    } else {
        (top + margin).min(bottom - h)
    };
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pause_setting_mapping_matches_expected_pages() {
        assert_eq!(pause_setting_mapping(6), Some((1, 6)));
        assert_eq!(pause_setting_mapping(7), Some((2, 0)));
        assert_eq!(pause_setting_mapping(9), Some((2, 2)));
        assert_eq!(pause_setting_mapping(10), Some((2, 4)));
        assert_eq!(pause_setting_mapping(13), Some((2, 7)));
        assert_eq!(pause_setting_mapping(15), Some((3, 5)));
        assert_eq!(pause_setting_mapping(18), Some((3, 7)));
        assert_eq!(pause_setting_mapping(0), None);
        assert_eq!(pause_setting_mapping(14), None);
        assert_eq!(pause_setting_mapping(16), None);
    }

    #[test]
    fn toast_origin_places_and_clamps_correctly() {
        assert_eq!(toast_origin(100, 50, 1700, 950, 420, 92, 24, Corner::TopRight), (1256, 74));
        assert_eq!(toast_origin(100, 50, 1700, 950, 420, 92, 24, Corner::TopLeft), (124, 74));
        assert_eq!(toast_origin(100, 50, 1700, 950, 420, 92, 24, Corner::BottomLeft), (124, 834));
        assert_eq!(toast_origin(100, 50, 1700, 950, 420, 92, 24, Corner::BottomRight), (1256, 834));
        assert_eq!(toast_origin(0, 0, 430, 100, 420, 92, 24, Corner::BottomRight), (0, 0));
        assert_eq!(toast_origin(0, 0, 430, 100, 420, 92, 24, Corner::TopLeft), (10, 8));
        assert_eq!(toast_origin(444, 50, 1700, 950, 420, 92, 24, Corner::BottomCenter), (862, 834));
    }

    #[test]
    fn build_ui_keys_tracks_chords_and_navigation() {
        let alt_keys = build_ui_keys(false, false, true, false, |vk| vk == 0x0d || vk == 0x09);
        assert!(!alt_keys[13]);
        assert!(!alt_keys[14]);
        let plain_keys = build_ui_keys(false, false, false, false, |vk| vk == 0x0d || vk == 0x09);
        assert!(plain_keys[13]);
        assert!(plain_keys[14]);
        let keys = build_ui_keys(true, true, true, false, |vk| vk == 0x54 || vk == 0x77);
        assert!(!keys[0]);
        assert!(keys[3]); // Ctrl+Shift+Alt+T
        assert!(keys[5] == false);
        assert!(keys[15]); // Ctrl+Shift+Alt+F8
    }

    #[test]
    fn settings_navigation_helpers_wrap_and_return_to_root() {
        let (mut open, mut page, mut row) = (true, 2, 0);
        settings_move_row(page, &mut row, false);
        assert_eq!(row, settings::page_rows(page) - 1);
        settings_move_row(page, &mut row, true);
        assert_eq!(row, 0);
        settings_back(&mut open, &mut page, &mut row);
        assert!(open);
        assert_eq!(page, settings::ROOT);
        assert_eq!(row, 1);
        settings_back(&mut open, &mut page, &mut row);
        assert!(!open);
        assert_eq!(row, 0);
    }
}
