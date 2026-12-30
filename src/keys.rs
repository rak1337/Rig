//! System-wide key remapping, macro playback and keypress feed.
//!
//! All of it runs off one CGEventTap, which needs Accessibility permission. The
//! tap lives on its own run loop thread; nothing here touches the HID path.

use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

type CGEventRef = *mut c_void;
type CGEventTapProxy = *mut c_void;
type CFMachPortRef = *mut c_void;
type CFRunLoopSourceRef = *mut c_void;
type CFRunLoopRef = *mut c_void;

const KEY_DOWN: u32 = 10;
const KEY_UP: u32 = 11;
const FLAGS_CHANGED: u32 = 12;
const KEYCODE_FIELD: u32 = 9;
const AUTOREPEAT_FIELD: u32 = 8;
const SOURCE_USER_DATA_FIELD: u32 = 42;
const SYNTHETIC_TAG: i64 = 0x5249_4721; // "RIG!"
const HID_TAP: u32 = 0;
const CONTROL_FLAG: u64 = 0x0004_0000;
const OPTION_FLAG: u64 = 0x0008_0000;

/// ⌃⌥ combinations, so nothing collides with normal typing.
const HOTKEYS: [(u16, &str); 4] = [
    (37, "toggle_off"),     // ⌃⌥L
    (124, "next_effect"),   // ⌃⌥→
    (126, "brightness_up"), // ⌃⌥↑
    (125, "brightness_down"),
];

const TAP_DISABLED_TIMEOUT: u32 = 0xFFFF_FFFE;
const TAP_DISABLED_USER_INPUT: u32 = 0xFFFF_FFFF;

/// Live tap port, so the callback can re-enable itself and the UI can tell
/// whether the tap is actually running.
static TAP_PORT: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events_of_interest: u64,
        callback: extern "C" fn(CGEventTapProxy, u32, CGEventRef, *mut c_void) -> CGEventRef,
        user_info: *mut c_void,
    ) -> CFMachPortRef;
    fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;
    fn CGEventGetFlags(event: CGEventRef) -> u64;
    fn CGEventSetIntegerValueField(event: CGEventRef, field: u32, value: i64);
    fn CGEventCreateKeyboardEvent(source: *mut c_void, keycode: u16, down: bool) -> CGEventRef;
    fn CGEventPost(tap: u32, event: CGEventRef);
    fn AXIsProcessTrusted() -> bool;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFMachPortCreateRunLoopSource(
        allocator: *const c_void,
        port: CFMachPortRef,
        order: isize,
    ) -> CFRunLoopSourceRef;
    fn CFRunLoopAddSource(run_loop: CFRunLoopRef, source: CFRunLoopSourceRef, mode: *const c_void);
    fn CFRunLoopGetCurrent() -> CFRunLoopRef;
    fn CFRunLoopRun();
    fn CFRelease(cf: *const c_void);
    static kCFRunLoopCommonModes: *const c_void;
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Step {
    pub key: u16,
    pub down: bool,
    pub at_ms: u64,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Macro {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub trigger: Option<u16>,
    pub steps: Vec<Step>,
}

/// Longer than any effect needs a press for.
const PRESS_LIFE: Duration = Duration::from_millis(1200);

fn forget_old(presses: &mut Vec<(u16, Instant)>, now: Instant) {
    presses.retain(|(_, at)| now.duration_since(*at) < PRESS_LIFE);
}

#[derive(Default)]
struct Shared {
    remaps: Mutex<HashMap<u16, u16>>,
    recording: Mutex<Option<Vec<Step>>>,
    recording_start: Mutex<Option<Instant>>,
    /// (keycode, when) for the keypresses of the last `PRESS_LIFE`, which the effects draw from.
    presses: Mutex<Vec<(u16, Instant)>>,
    triggers: Mutex<HashMap<u16, Vec<Step>>>,
    commands: Mutex<Vec<String>>,
    hyper_key: Mutex<Option<u16>>,
    layer2: Mutex<HashMap<u16, u16>>,
    /// Keys held down, each with the keycode its press was sent as.
    held: Mutex<HashMap<u16, u16>>,
}

impl Shared {
    /// The keycode to send for a press or release. A release, and every repeat,
    /// goes out as whatever the press did: the layer may have changed since, and
    /// a key pressed as one thing and released as another stays down.
    fn route(&self, keycode: u16, down: bool, repeat: bool) -> u16 {
        let sent = self.held.lock().unwrap().get(&keycode).copied();
        if !down {
            self.held.lock().unwrap().remove(&keycode);
            return sent.unwrap_or(keycode);
        }
        if let (true, Some(sent)) = (repeat, sent) {
            return sent;
        }

        let hyper = *self.hyper_key.lock().unwrap();
        let hypershifted = hyper.is_some_and(|key| {
            key == keycode || self.held.lock().unwrap().contains_key(&key)
        });
        let table = if hypershifted { &self.layer2 } else { &self.remaps };
        let target = table.lock().unwrap().get(&keycode).copied().unwrap_or(keycode);
        self.held.lock().unwrap().insert(keycode, target);
        target
    }
}

pub struct Engine {
    shared: Arc<Shared>,
}

impl Engine {
    pub fn new() -> Engine {
        Engine {
            shared: Arc::new(Shared::default()),
        }
    }

    pub fn trusted(&self) -> bool {
        unsafe { AXIsProcessTrusted() }
    }

    pub fn start(&self) {
        let shared = Arc::clone(&self.shared);
        std::thread::spawn(move || {
            let context = Arc::into_raw(shared) as *mut c_void;
            let mask = (1u64 << KEY_DOWN) | (1u64 << KEY_UP) | (1u64 << FLAGS_CHANGED);
            loop {
                // Permission can be granted while we are already running, so keep
                // trying instead of giving up on the first failure.
                unsafe {
                    if !AXIsProcessTrusted() {
                        std::thread::sleep(Duration::from_secs(2));
                        continue;
                    }
                    let tap = CGEventTapCreate(HID_TAP, 0, 0, mask, callback, context);
                    if tap.is_null() {
                        std::thread::sleep(Duration::from_secs(2));
                        continue;
                    }
                    TAP_PORT.store(tap, Ordering::SeqCst);
                    // A fresh tap has no keys held; stale state would latch Hypershift.
                    (*(context as *const Shared)).held.lock().unwrap().clear();
                    let source = CFMachPortCreateRunLoopSource(std::ptr::null(), tap, 0);
                    CFRunLoopAddSource(CFRunLoopGetCurrent(), source, kCFRunLoopCommonModes);
                    CGEventTapEnable(tap, true);
                    CFRunLoopRun();
                    TAP_PORT.store(std::ptr::null_mut(), Ordering::SeqCst);
                }
                std::thread::sleep(Duration::from_secs(1));
            }
        });
    }

    /// Whether the event tap is installed right now.
    pub fn tap_active(&self) -> bool {
        !TAP_PORT.load(Ordering::SeqCst).is_null()
    }

    pub fn set_remaps(&self, remaps: &[(u16, u16)]) {
        let mut map = self.shared.remaps.lock().unwrap();
        map.clear();
        for (from, to) in remaps {
            map.insert(*from, *to);
        }
    }

    pub fn set_hypershift(&self, key: Option<u16>, layer2: &[(u16, u16)]) {
        *self.shared.hyper_key.lock().unwrap() = key;
        let mut map = self.shared.layer2.lock().unwrap();
        map.clear();
        for (from, to) in layer2 {
            map.insert(*from, *to);
        }
    }

    pub fn set_triggers(&self, triggers: &[(u16, Vec<Step>)]) {
        let mut map = self.shared.triggers.lock().unwrap();
        map.clear();
        for (key, steps) in triggers {
            map.insert(*key, steps.clone());
        }
    }

    pub fn start_recording(&self) {
        *self.shared.recording.lock().unwrap() = Some(Vec::new());
        *self.shared.recording_start.lock().unwrap() = Some(Instant::now());
    }

    pub fn stop_recording(&self) -> Vec<Step> {
        let steps = self.shared.recording.lock().unwrap().take().unwrap_or_default();
        *self.shared.recording_start.lock().unwrap() = None;
        steps
    }

    pub fn is_recording(&self) -> bool {
        self.shared.recording.lock().unwrap().is_some()
    }

    pub fn recorded_len(&self) -> usize {
        self.shared
            .recording
            .lock()
            .unwrap()
            .as_ref()
            .map(|steps| steps.len())
            .unwrap_or(0)
    }

    /// Keypresses of the last `PRESS_LIFE`, with their age in seconds. They stay for the
    /// frames after this one, so a ring can travel and a lit key can fade.
    pub fn recent_presses(&self) -> Vec<(u16, f32)> {
        let now = Instant::now();
        let mut presses = self.shared.presses.lock().unwrap();
        forget_old(&mut presses, now);
        presses
            .iter()
            .map(|(key, at)| (*key, now.duration_since(*at).as_secs_f32()))
            .collect()
    }

    /// Actions requested by a global hotkey, for the caller to apply.
    pub fn drain_commands(&self) -> Vec<String> {
        std::mem::take(&mut *self.shared.commands.lock().unwrap())
    }

    pub fn play(&self, steps: Vec<Step>) {
        play_steps(steps);
    }
}

fn play_steps(steps: Vec<Step>) {
    std::thread::spawn(move || unsafe {
        let start = Instant::now();
        for step in steps {
            let target = Duration::from_millis(step.at_ms);
            let elapsed = start.elapsed();
            if target > elapsed {
                std::thread::sleep(target - elapsed);
            }
            let event = CGEventCreateKeyboardEvent(std::ptr::null_mut(), step.key, step.down);
            if event.is_null() {
                continue;
            }
            // Tag it so the tap ignores its own playback.
            CGEventSetIntegerValueField(event, SOURCE_USER_DATA_FIELD, SYNTHETIC_TAG);
            CGEventPost(HID_TAP, event);
            CFRelease(event);
        }
    });
}

extern "C" fn callback(
    _proxy: CGEventTapProxy,
    event_type: u32,
    event: CGEventRef,
    user_info: *mut c_void,
) -> CGEventRef {
    unsafe {
        // The system disables a tap that takes too long; turn it back on.
        if event_type == TAP_DISABLED_TIMEOUT || event_type == TAP_DISABLED_USER_INPUT {
            let port = TAP_PORT.load(Ordering::SeqCst);
            if !port.is_null() {
                CGEventTapEnable(port, true);
            }
            return event;
        }

        if event.is_null() || user_info.is_null() {
            return event;
        }
        let shared = &*(user_info as *const Shared);

        if CGEventGetIntegerValueField(event, SOURCE_USER_DATA_FIELD) == SYNTHETIC_TAG {
            return event;
        }

        let keycode = CGEventGetIntegerValueField(event, KEYCODE_FIELD) as u16;

        if event_type == KEY_DOWN || event_type == KEY_UP {
            if let Some(buffer) = shared.recording.lock().unwrap().as_mut() {
                let at_ms = shared
                    .recording_start
                    .lock()
                    .unwrap()
                    .map(|start| start.elapsed().as_millis() as u64)
                    .unwrap_or(0);
                buffer.push(Step {
                    key: keycode,
                    down: event_type == KEY_DOWN,
                    at_ms,
                });
            }
        }

        if event_type == KEY_DOWN {
            let flags = CGEventGetFlags(event);
            if flags & (CONTROL_FLAG | OPTION_FLAG) == (CONTROL_FLAG | OPTION_FLAG) {
                if let Some((_, action)) = HOTKEYS.iter().find(|(key, _)| *key == keycode) {
                    shared.commands.lock().unwrap().push((*action).to_string());
                    return std::ptr::null_mut();
                }
            }

            {
                let now = Instant::now();
                let mut presses = shared.presses.lock().unwrap();
                forget_old(&mut presses, now);
                presses.push((keycode, now));
            }
            let triggered = shared.triggers.lock().unwrap().get(&keycode).cloned();
            if let Some(steps) = triggered {
                play_steps(steps);
                // Consume the trigger so the bound key does not also type.
                return std::ptr::null_mut();
            }
        }

        if event_type != FLAGS_CHANGED {
            let repeat = CGEventGetIntegerValueField(event, AUTOREPEAT_FIELD) != 0;
            let target = shared.route(keycode, event_type == KEY_DOWN, repeat);
            if target != keycode {
                CGEventSetIntegerValueField(event, KEYCODE_FIELD, target as i64);
            }
        }

        event
    }
}

/// Keycode to LED cell (row * 22 + column) for the BlackWidow TE Chroma.
pub fn cell_for_keycode(key: u16) -> Option<usize> {
    let cell = match key {
        0 => 68,   // A
        1 => 69,   // S
        2 => 70,   // D
        3 => 71,   // F
        4 => 73,   // H
        5 => 72,   // G
        6 => 91,   // Z
        7 => 92,   // X
        8 => 93,   // C
        9 => 94,   // V
        11 => 95,  // B
        12 => 46,  // Q
        13 => 47,  // W
        14 => 48,  // E
        15 => 49,  // R
        16 => 51,  // Y
        17 => 50,  // T
        18 => 24,  // 1
        19 => 25,  // 2
        20 => 26,  // 3
        21 => 27,  // 4
        22 => 29,  // 6
        23 => 28,  // 5
        24 => 35,  // =
        25 => 32,  // 9
        26 => 30,  // 7
        27 => 34,  // -
        28 => 31,  // 8
        29 => 33,  // 0
        30 => 57,  // ]
        31 => 54,  // O
        32 => 52,  // U
        33 => 56,  // [
        34 => 53,  // I
        35 => 55,  // P
        36 => 80,  // Return
        37 => 76,  // L
        38 => 74,  // J
        39 => 78,  // '
        40 => 75,  // K
        41 => 77,  // ;
        42 => 58,  // backslash
        43 => 98,  // ,
        44 => 100, // /
        45 => 96,  // N
        46 => 97,  // M
        47 => 99,  // .
        48 => 45,  // Tab
        49 => 117, // Space
        50 => 23,  // `
        51 => 36,  // Delete
        53 => 1,   // Escape
        55 => 112, // Command
        56 => 89,  // Shift
        57 => 67,  // Caps
        58 => 113, // Option
        59 => 111, // Control
        60 => 102, // Right shift
        61 => 121, // Right option
        62 => 124, // Right control
        96 => 7,   // F5
        97 => 8,   // F6
        98 => 9,   // F7
        99 => 5,   // F3
        100 => 10, // F8
        101 => 11, // F9
        103 => 13, // F11
        109 => 12, // F10
        111 => 14, // F12
        115 => 38, // Home
        116 => 39, // PageUp
        117 => 59, // Forward delete
        118 => 6,  // F4
        119 => 60, // End
        120 => 4,  // F2
        121 => 61, // PageDown
        122 => 3,  // F1
        123 => 125, // Left
        124 => 127, // Right
        125 => 126, // Down
        126 => 104, // Up
        _ => return None,
    };
    Some(cell)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letter_keys_map_to_distinct_cells() {
        let mut seen = std::collections::HashSet::new();
        // 10 is unused on ANSI boards, so the letter block is 0..9 and 11..17.
        for keycode in (0..=9u16).chain(11..=17) {
            let cell = cell_for_keycode(keycode).expect("letters must map");
            assert!(cell < 6 * 22);
            assert!(seen.insert(cell), "keycode {keycode} collides");
        }
    }

    #[test]
    fn space_and_escape_land_where_they_should() {
        assert_eq!(cell_for_keycode(49), Some(5 * 22 + 7));
        assert_eq!(cell_for_keycode(53), Some(1));
    }

    #[test]
    fn a_key_is_released_as_what_it_was_pressed_as() {
        const HYPER: u16 = 50;
        const J: u16 = 38;
        const LEFT: u16 = 123;
        let engine = Engine::new();
        engine.set_hypershift(Some(HYPER), &[(J, LEFT)]);
        let shared = &engine.shared;

        // Hyper down, J down, hyper up, J up.
        shared.route(HYPER, true, false);
        assert_eq!(shared.route(J, true, false), LEFT);
        shared.route(HYPER, false, false);
        assert_eq!(shared.route(J, true, true), LEFT, "repeats follow the press");
        assert_eq!(shared.route(J, false, false), LEFT);

        // The other way round: J is held first, and stays J.
        assert_eq!(shared.route(J, true, false), J);
        shared.route(HYPER, true, false);
        assert_eq!(shared.route(J, true, true), J);
        assert_eq!(shared.route(J, false, false), J);

        // A new press while hyper is still held uses the layer.
        assert_eq!(shared.route(J, true, false), LEFT);
    }

    #[test]
    fn a_remap_changed_mid_press_still_releases_the_old_target() {
        let engine = Engine::new();
        engine.set_remaps(&[(0, 1)]);
        assert_eq!(engine.shared.route(0, true, false), 1);
        engine.set_remaps(&[]);
        assert_eq!(engine.shared.route(0, false, false), 1);
        assert_eq!(engine.shared.route(0, true, false), 0);
    }

    #[test]
    fn unknown_keys_are_not_guessed() {
        assert_eq!(cell_for_keycode(200), None);
    }

    #[test]
    fn a_press_stays_for_the_frames_after_it_and_then_goes() {
        let engine = Engine::new();
        let now = Instant::now();
        let ago = |ms| now.checked_sub(Duration::from_millis(ms)).expect("a clock past its start");
        engine.shared.presses.lock().unwrap().extend([(0, ago(5000)), (1, ago(300))]);
        for _frame in 0..3 {
            let presses = engine.recent_presses();
            assert_eq!(presses.len(), 1);
            assert_eq!(presses[0].0, 1);
            assert!(presses[0].1 >= 0.3);
        }
    }
}
