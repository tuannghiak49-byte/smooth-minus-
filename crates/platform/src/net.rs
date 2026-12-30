//! Connection, Wi-Fi networks, Bluetooth.
use crate::Post;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Devices::Bluetooth::*;
use windows::Devices::Enumeration::*;
use windows::Devices::Radios::*;
use windows::Foundation::TypedEventHandler;
use windows::Networking::Connectivity::*;
use windows::Win32::Devices::Properties::DEVPKEY_Device_FriendlyName;
use windows::Win32::Foundation::*;
use windows::Win32::Media::Audio::*;
use windows::Win32::NetworkManagement::WiFi::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::*;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Wifi {
    pub ssid: String,
    /// 0–100.
    pub signal: u32,
    pub secure: bool,
    pub known: bool,
    pub connected: bool,
    /// What Windows calls it; not always the name of the network.
    pub profile: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DeviceKind {
    Headphones,
    Speaker,
    Mouse,
    Keyboard,
    Gamepad,
    #[default]
    Other,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Bluetooth {
    pub name: String,
    pub connected: bool,
    pub battery: Option<u8>,
    pub kind: DeviceKind,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Net {
    pub online: bool,
    /// Name of the connection; the network's name on Wi-Fi.
    pub name: String,
    pub wireless: bool,
    /// 0–4.
    pub bars: u8,
    /// `None`: this computer has no such radio.
    pub wifi: Option<bool>,
    pub bluetooth: Option<bool>,
    pub networks: Vec<Wifi>,
    pub scanning: bool,
    /// Windows wants the location permission before it lists networks.
    pub blocked: bool,
    /// The network that could not be joined last time.
    pub failed: Option<String>,
    pub devices: Vec<Bluetooth>,
}
#[derive(Clone, Debug)]
pub enum Cmd {
    Refresh,
    /// Look around for Wi-Fi networks.
    Scan,
    Scanned(Instant),
    /// List paired Bluetooth devices.
    Devices,
    WifiPower(bool),
    BluetoothPower(bool),
    BluetoothToggle(String, bool),
    Connect(String, Option<String>),
    /// See whether joining this network has worked; so many looks are left, and whether to forget on failure.
    Check(String, u8, bool),
    Disconnect,
}

fn radio(kind: RadioKind) -> Option<Radio> {
    Radio::GetRadiosAsync().ok()?.join().ok()?.into_iter().find(|r| r.Kind().is_ok_and(|k| k == kind))
}
fn power(kind: RadioKind, on: bool) {
    let _ = Radio::RequestAccessAsync().and_then(|a| a.join());
    if let Some(r) = radio(kind) {
        let _ = r.SetStateAsync(if on { RadioState::On } else { RadioState::Off }).and_then(|a| a.join());
    }
}

fn status(n: &mut Net) {
    (n.online, n.name, n.wireless, n.bars) = (false, String::new(), false, 0);
    let Ok(p) = NetworkInformation::GetInternetConnectionProfile() else { return };
    n.online = p.GetNetworkConnectivityLevel().is_ok_and(|l| l == NetworkConnectivityLevel::InternetAccess);
    n.wireless = p.IsWlanConnectionProfile().unwrap_or(false);
    n.name = p.ProfileName().map(|s| s.to_string()).unwrap_or_default();
    n.bars = p.GetSignalBars().and_then(|b| b.Value()).unwrap_or(4).min(4);
}

struct Entry {
    wifi: Wifi,
    auth: DOT11_AUTH_ALGORITHM,
    cipher: DOT11_CIPHER_ALGORITHM,
}
struct Wlan {
    handle: HANDLE,
    interface: GUID,
}
impl Wlan {
    fn open() -> Option<Wlan> {
        unsafe {
            let (mut v, mut h) = (0, HANDLE::default());
            if WlanOpenHandle(2, None, &mut v, &mut h) != 0 {
                return None;
            }
            let mut l = std::ptr::null_mut();
            let mut w = Wlan { handle: h, interface: GUID::zeroed() };
            if WlanEnumInterfaces(h, None, &mut l) != 0 || l.is_null() {
                return None;
            }
            let ifaces = std::slice::from_raw_parts((*l).InterfaceInfo.as_ptr(), (*l).dwNumberOfItems as usize);
            let picked = ifaces
                .iter()
                .find(|i| i.isState == wlan_interface_state_connected)
                .or_else(|| ifaces.iter().find(|i| i.isState != wlan_interface_state_not_ready))
                .or_else(|| ifaces.first())
                .map(|i| i.InterfaceGuid);
            WlanFreeMemory(l as _);
            picked.map(|interface| {
                w.interface = interface;
                w
            })
        }
    }
    fn entries(&self) -> std::result::Result<Vec<Entry>, u32> {
        unsafe {
            let mut l = std::ptr::null_mut();
            let r = WlanGetAvailableNetworkList(self.handle, &self.interface, 0, None, &mut l);
            if r != 0 || l.is_null() {
                return Err(r);
            }
            let mut out: Vec<Entry> = vec![];
            for n in std::slice::from_raw_parts((*l).Network.as_ptr(), (*l).dwNumberOfItems as usize) {
                let s = &n.dot11Ssid;
                let ssid = String::from_utf8_lossy(&s.ucSSID[..(s.uSSIDLength as usize).min(32)]).into_owned();
                if ssid.is_empty() {
                    continue;
                }
                let w = Wifi {
                    ssid,
                    signal: n.wlanSignalQuality,
                    secure: n.bSecurityEnabled.as_bool(),
                    known: n.dwFlags & 2 != 0,
                    connected: n.dwFlags & 1 != 0,
                    profile: crate::util::text(&n.strProfileName),
                };
                match out.iter_mut().find(|o| o.wifi.ssid == w.ssid) {
                    Some(o) => {
                        if (!o.wifi.secure && w.secure) || (w.secure == o.wifi.secure && w.signal > o.wifi.signal) {
                            o.auth = n.dot11DefaultAuthAlgorithm;
                            o.cipher = n.dot11DefaultCipherAlgorithm;
                        }
                        o.wifi.signal = o.wifi.signal.max(w.signal);
                        o.wifi.known |= w.known;
                        // Two different ones can have the same name. Better to ask for a password in vain.
                        o.wifi.secure |= w.secure;
                        if o.wifi.profile.is_empty() {
                            o.wifi.profile = w.profile;
                        }
                        o.wifi.connected |= w.connected;
                    }
                    None => out.push(Entry { wifi: w, auth: n.dot11DefaultAuthAlgorithm, cipher: n.dot11DefaultCipherAlgorithm }),
                }
            }
            WlanFreeMemory(l as _);
            out.sort_by_key(|e| (!e.wifi.connected, !e.wifi.known, std::cmp::Reverse(e.wifi.signal)));
            Ok(out)
        }
    }
    fn read(&self, net: &mut Net) {
        match self.list() {
            Ok(l) => (net.networks, net.blocked) = (l, false),
            Err(e) => net.blocked = e == ERROR_ACCESS_DENIED.0,
        }
    }
    fn list(&self) -> std::result::Result<Vec<Wifi>, u32> {
        self.entries().map(|v| v.into_iter().map(|e| e.wifi).collect())
    }
    /// `Some(forget_on_fail)` when a connection attempt started.
    fn connect(&self, ssid: &str, password: Option<&str>) -> Option<bool> {
        let entries = self.entries().unwrap_or_default();
        // Gone since the list was shown.
        let e = entries.iter().find(|e| e.wifi.ssid == ssid)?;
        let save = |xml: String, replace: bool| unsafe {
            let mut why = 0;
            WlanSetProfile(self.handle, &self.interface, 0, &HSTRING::from(xml), None, replace, None, &mut why) == 0
        };
        let (name, forget_on_fail) = match password {
            Some(p) => {
                let xml = profile_for(ssid, p, e.auth, e.cipher)?;
                if !save(xml, true) {
                    return None;
                }
                (ssid, !e.wifi.known)
            }
            None if e.wifi.known => (e.wifi.profile.as_str(), false),
            None if !e.wifi.secure => {
                let xml = profile_for(ssid, "", e.auth, e.cipher)?;
                if !save(xml, false) {
                    return None;
                }
                (ssid, false)
            }
            None => return None,
        };
        let name = HSTRING::from(name);
        let c = WLAN_CONNECTION_PARAMETERS { wlanConnectionMode: wlan_connection_mode_profile, strProfile: PCWSTR(name.as_ptr()), dot11BssType: dot11_BSS_type_any, ..Default::default() };
        if unsafe { WlanConnect(self.handle, &self.interface, &c, None) } != 0 {
            if forget_on_fail {
                self.forget(ssid);
            }
            return None;
        }
        Some(forget_on_fail)
    }
    fn forget(&self, profile: &str) {
        unsafe {
            WlanDeleteProfile(self.handle, &self.interface, &HSTRING::from(profile), None);
        }
    }
}
impl Drop for Wlan {
    fn drop(&mut self) {
        unsafe {
            WlanCloseHandle(self.handle, None);
        }
    }
}

// WlanScan returns before Windows has a new list. Keep the handle until the
// answer, without holding up requests to join a network or switch Wi-Fi off.
struct Scan {
    // Dropped first: WlanCloseHandle waits for callbacks using `notice`.
    wlan: Wlan,
    notice: Arc<Notice>,
}
struct Notice {
    interface: GUID,
    until: Instant,
    tx: Sender<Cmd>,
}
unsafe extern "system" fn scanned(data: *mut L2_NOTIFICATION_DATA, context: *mut std::ffi::c_void) {
    let (Some(d), Some(n)) = (unsafe { data.as_ref() }, unsafe { context.cast::<Notice>().as_ref() }) else { return };
    if d.NotificationSource != WLAN_NOTIFICATION_SOURCE_ACM || d.InterfaceGuid != n.interface {
        return;
    }
    let code = WLAN_NOTIFICATION_ACM(d.NotificationCode as i32);
    if code == wlan_notification_acm_scan_complete || code == wlan_notification_acm_scan_fail {
        let _ = n.tx.send(Cmd::Scanned(n.until));
    }
}
impl Scan {
    fn start(wlan: Wlan, tx: Sender<Cmd>) -> Option<Self> {
        let notice = Arc::new(Notice { interface: wlan.interface, until: Instant::now() + Duration::from_secs(4), tx });
        let scan = Self { wlan, notice };
        let w = &scan.wlan;
        unsafe {
            // If notifications are unavailable the deadline still gives us one fresh read.
            WlanRegisterNotification(w.handle, WLAN_NOTIFICATION_SOURCE_ACM, false, Some(scanned), Some(Arc::as_ptr(&scan.notice).cast()), None, None);
            (WlanScan(w.handle, &w.interface, None, None, None) == 0).then_some(scan)
        }
    }
    fn next(rx: &Receiver<Cmd>, until: Option<Instant>) -> Option<Cmd> {
        let Some(until) = until else { return rx.recv().ok() };
        match rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(c) => Some(c),
            Err(RecvTimeoutError::Timeout) => Some(Cmd::Scanned(until)),
            Err(RecvTimeoutError::Disconnected) => None,
        }
    }
}

fn profile_for(ssid: &str, password: &str, auth: DOT11_AUTH_ALGORITHM, cipher: DOT11_CIPHER_ALGORITHM) -> Option<String> {
    let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
    let enc = if cipher == DOT11_CIPHER_ALGO_TKIP { "TKIP" } else { "AES" };
    let (auth_name, enc_name, mode, has_key) = match auth {
        DOT11_AUTH_ALGO_80211_OPEN => ("open", "none", "manual", false),
        DOT11_AUTH_ALGO_WPA3_SAE => ("WPA3SAE", "AES", "auto", true),
        DOT11_AUTH_ALGO_RSNA_PSK => ("WPA2PSK", enc, "auto", true),
        DOT11_AUTH_ALGO_WPA_PSK => ("WPAPSK", enc, "auto", true),
        _ => return None,
    };
    if has_key && password.is_empty() {
        return None;
    }
    let key = if has_key { format!("<sharedKey><keyType>passPhrase</keyType><protected>false</protected><keyMaterial>{}</keyMaterial></sharedKey>", esc(password)) } else { String::new() };
    // Anybody can put up an open network with the same name, so those are never joined unasked.
    let s = esc(ssid);
    Some(format!("<?xml version=\"1.0\"?><WLANProfile xmlns=\"http://www.microsoft.com/networking/WLAN/profile/v1\"><name>{s}</name><SSIDConfig><SSID><name>{s}</name></SSID></SSIDConfig><connectionType>ESS</connectionType><connectionMode>{mode}</connectionMode><MSM><security><authEncryption><authentication>{auth_name}</authentication><encryption>{enc_name}</encryption><useOneX>false</useOneX></authEncryption>{key}</security></MSM></WLANProfile>"))
}

const CLASS_MOUSE: GUID = GUID::from_u128(0x4d36e96f_e325_11ce_bfc1_08002be10318);
const CLASS_KEYBOARD: GUID = GUID::from_u128(0x4d36e96b_e325_11ce_bfc1_08002be10318);
const CLASS_AUDIO_ENDPOINT: GUID = GUID::from_u128(0xc166523c_fe0c_4a94_a586_f1a80cfbbf3e);
const CLASS_MEDIA: GUID = GUID::from_u128(0x4d36e96c_e325_11ce_bfc1_08002be10318);
const CLASS_XBOX: GUID = GUID::from_u128(0xd61ca365_5af4_4486_998b_9db4734c6ca3);
const CLASS_XUSB: GUID = GUID::from_u128(0x05f5cfe2_4733_4950_a6bb_07aad01a3a84);

fn class_kind(g: GUID) -> DeviceKind {
    match g {
        CLASS_XBOX | CLASS_XUSB => DeviceKind::Gamepad,
        CLASS_MOUSE => DeviceKind::Mouse,
        CLASS_KEYBOARD => DeviceKind::Keyboard,
        CLASS_AUDIO_ENDPOINT | CLASS_MEDIA => DeviceKind::Headphones,
        _ => DeviceKind::Other,
    }
}

fn kind_rank(k: DeviceKind) -> u8 {
    match k {
        DeviceKind::Other => 0,
        DeviceKind::Headphones | DeviceKind::Speaker => 1,
        DeviceKind::Mouse => 2,
        DeviceKind::Keyboard => 3,
        DeviceKind::Gamepad => 4,
    }
}

fn bt_appearance_kind(appearance: u16) -> DeviceKind {
    match appearance {
        961 => DeviceKind::Keyboard,
        962 => DeviceKind::Mouse,
        963 | 964 => DeviceKind::Gamepad,
        2112..=2127 => DeviceKind::Speaker,
        2368..=2383 => DeviceKind::Headphones,
        _ => DeviceKind::Other,
    }
}

/// Returns `(kind, definite)`. Portable speakers with a built-in mic often advertise CoD minor `1` or `2`
/// (Headset / Hands-Free), so those are treated as soft hints that can be refined by name or audio FormFactor.
fn bt_cod_kind(major: u16, minor: u16) -> (DeviceKind, bool) {
    match major {
        4 => match minor {
            // 5=Loudspeaker, 7=Portable Audio, 8=Car Audio, 10=HiFi Audio, 13=Display and Loudspeaker.
            5 | 7 | 8 | 10 | 13 => (DeviceKind::Speaker, true),
            6 => (DeviceKind::Headphones, true),
            1 | 2 => (DeviceKind::Headphones, false),
            _ => (DeviceKind::Other, false),
        },
        5 => match minor & 0x0f {
            1 | 2 => (DeviceKind::Gamepad, true),
            _ if minor & 0x10 != 0 => (DeviceKind::Keyboard, true),
            _ if minor & 0x20 != 0 => (DeviceKind::Mouse, true),
            _ => (DeviceKind::Other, false),
        },
        _ => (DeviceKind::Other, false),
    }
}

/// Unambiguous device-type words in a name (works regardless of brand).
fn classify_generic(name: &str) -> DeviceKind {
    const GAMEPADS: &[&str] = &["controller", "gamepad", "dualsense", "dualshock", "joy-con", "joycon", "joystick", "tay cầm", "tay cam"];
    const MICE: &[&str] = &["mouse", "chuột", "chuot", "trackball", "trackpad"];
    const KEYBOARDS: &[&str] = &["keyboard", "bàn phím", "ban phim", "numpad", "keypad", "type cover"];
    const SPEAKERS: &[&str] = &["speaker", "loa", "soundbar", "subwoofer", "homepod", "boombox", "soundlink", "speakerphone"];
    const HEADPHONES: &[&str] = &["headphone", "headset", "earbud", "earphone", "earpiece", "airpod", "buds", "tai nghe", "hands-free", "tws"];
    let s = name.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| s.contains(w));
    if has(GAMEPADS) {
        DeviceKind::Gamepad
    } else if has(MICE) {
        DeviceKind::Mouse
    } else if has(KEYBOARDS) {
        DeviceKind::Keyboard
    } else if has(SPEAKERS) {
        DeviceKind::Speaker
    } else if has(HEADPHONES) {
        DeviceKind::Headphones
    } else {
        DeviceKind::Other
    }
}

/// Specific, single-category product-line hints (no ambiguous multi-category brand names).
fn classify_model(name: &str) -> DeviceKind {
    const GAMEPADS: &[&str] = &["xbox", "8bitdo", "flydigi", "vader", "gamesir", "gulikit", "kk3", "kingkong", "machenike", "easysmx", "scuf", "stadia", "razer kishi", "wolverine"];
    const MICE: &[&str] = &["mx master", "mx anywhere", "mx vertical", "mx ergo", "logi lift", "pebble m", "superlight", "deathadder", "basilisk", "orochi", "viper", "cobra", "naga"];
    const MICE_MORE: &[&str] = &["g304", "g305", "g309", "g502", "g604", "g703", "g903", "aerox", "rival", "model o", "model d", "lamzu", "pulsar", "vxe", "vgn", "dragonfly", "zaopin"];
    const KEYBOARDS: &[&str] = &["k380", "k480", "k580", "k780", "k855", "mx keys", "mx mechanical", "pop keys", "ergo k860", "nuphy", "air75", "air60", "air96", "lofree", "hhkb"];
    const KEYBOARDS_MORE: &[&str] = &["rk61", "rk68", "rk71", "rk84", "rk87", "rk96", "rk100", "leobog", "hi75", "hi8", "monsgeek", "cidoo", "rainy75", "crush80", "leopold", "filco", "varmilo"];
    const KEYBOARDS_PRO: &[&str] = &["keychron k", "keychron q", "keychron v", "keychron b", "aula f", "akko 30", "akko 50", "ajazz ak", "feker", "xinmeng", "ducky", "anne pro", "blackwidow"];
    const SPEAKERS_A: &[&str] = &["xboom", "lg-pk", "lg-pl", "lg-pn", "lg pk", "lg pl", "lg pn", "jbl go", "jbl flip", "jbl charge", "jbl clip", "jbl pulse", "jbl xtreme", "jbl partybox"];
    const SPEAKERS_B: &[&str] = &["jbl authentic", "jbl horizon", "jbl wind", "jbl tuner", "jbl encore", "srs-", "ult field", "ult tower", "soundtouch", "bose revolve", "bose flex", "bose micro"];
    const SPEAKERS_C: &[&str] = &["emberton", "willen", "kilburn", "acton", "stanmore", "woburn", "stockwell", "tufton", "middleton", "onyx studio", "aura studio", "soundsticks", "harman"];
    const SPEAKERS_D: &[&str] = &["soundcore motion", "soundcore flare", "soundcore boom", "soundcore rave", "soundcore select", "soundcore glow", "soundcore mini", "motion+", "motion 300"];
    const SPEAKERS_E: &[&str] = &["wonderboom", "megaboom", "hyperboom", "epicboom", "ue boom", "stormbox", "xsound", "tronsmart", "sonos roam", "sonos move", "sonos era", "beosound", "beolit"];
    const SPEAKERS_F: &[&str] = &["beats pill", "echo dot", "echo pop", "echo studio", "nest audio", "nest mini", "xiaomi sound", "mi portable", "sound joy", "jabra speak", "poly sync", "uboom"];
    const SPEAKERS_G: &[&str] = &["w-king", "zealot", "doss soundbox", "soundbox", "edifier r", "edifier d", "edifier mr", "edifier mp", "edifier qd", "beoplay a1", "beoplay p", "zeppelin"];
    const HEADPHONES_A: &[&str] = &["wh-1000", "wf-1000", "wh-ch", "wf-c", "wh-xb", "wf-xb", "linkbuds", "ult wear", "inzone", "xm3", "xm4", "xm5", "xm6", "quietcomfort", "qc35", "qc45", "qc ultra"];
    const HEADPHONES_B: &[&str] = &["nc 700", "soundsport", "momentum", "accentum", "beats solo", "beats studio", "beats fit", "beats flex", "powerbeats", "freebuds", "freelace", "freeclip", "enco"];
    const HEADPHONES_C: &[&str] = &["jbl tune", "jbl live", "jbl tour", "jbl wave", "jbl vibe", "jbl quantum", "jbl endurance", "jbl reflect", "marshall major", "marshall minor", "marshall monitor"];
    const HEADPHONES_D: &[&str] = &["marshall motif", "major iii", "major iv", "major v", "minor iii", "minor iv", "soundpeats", "qcy", "haylou", "moondrop", "space travel", "shokz", "openrun"];
    const HEADPHONES_E: &[&str] = &["openfit", "opencomm", "aftershokz", "nothing ear", "baseus bowie", "baseus wm", "baseus d02", "baseus h1", "havit life", "havit i", "havit h6", "tone free"];
    const HEADPHONES_F: &[&str] = &["liberty", "space one", "space q", "life q", "life p", "arctis", "ath-m", "ath-ck", "ath-twx", "barracuda", "blackshark", "kraken", "cloud alpha", "cloud ii"];
    const HEADPHONES_G: &[&str] = &["cloud iii", "cloud stinger", "g pro x", "g733", "g435", "jabra elite", "jabra evolve", "beoplay h", "beoplay ex", "beoplay eq", "edifier w", "neobuds", "bathys"];
    let s = name.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| s.contains(w));
    if has(GAMEPADS) {
        DeviceKind::Gamepad
    } else if has(MICE) || has(MICE_MORE) {
        DeviceKind::Mouse
    } else if has(KEYBOARDS) || has(KEYBOARDS_MORE) || has(KEYBOARDS_PRO) {
        DeviceKind::Keyboard
    } else if has(SPEAKERS_A) || has(SPEAKERS_B) || has(SPEAKERS_C) || has(SPEAKERS_D) || has(SPEAKERS_E) || has(SPEAKERS_F) || has(SPEAKERS_G) {
        DeviceKind::Speaker
    } else if has(HEADPHONES_A) || has(HEADPHONES_B) || has(HEADPHONES_C) || has(HEADPHONES_D) || has(HEADPHONES_E) || has(HEADPHONES_F) || has(HEADPHONES_G) {
        DeviceKind::Headphones
    } else {
        DeviceKind::Other
    }
}

fn merge_battery(slot: &mut Option<u8>, v: u8) {
    let v = v.min(100);
    *slot = Some(match *slot {
        Some(prev) if prev > 0 && v > 0 => prev.min(v),
        Some(prev) if prev > 0 => prev,
        _ => v,
    });
}

fn battery_prop(p: &windows_collections::IMapView<HSTRING, IInspectable>, key: &HSTRING) -> Option<u8> {
    let v = p.Lookup(key).ok()?;
    if let Ok(r) = v.cast::<windows::Foundation::IReference<u8>>() {
        return r.Value().ok();
    }
    if let Ok(r) = v.cast::<windows::Foundation::IReference<u16>>() {
        return r.Value().ok().and_then(|n| u8::try_from(n).ok());
    }
    if let Ok(r) = v.cast::<windows::Foundation::IReference<u32>>() {
        return r.Value().ok().and_then(|n| u8::try_from(n).ok());
    }
    v.cast::<windows::Foundation::IReference<i32>>().ok()?.Value().ok().and_then(|n| u8::try_from(n).ok())
}

/// Active audio render endpoints by ContainerId: Speakers (1) / LineLevel (2) vs Headphones (3) / Headset (5).
fn audio_form_factors() -> Vec<(String, DeviceKind)> {
    unsafe {
        let Ok(e) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) else { return vec![] };
        let Ok(all) = e.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else { return vec![] };
        let count = all.GetCount().unwrap_or(0);
        let mut out: Vec<(String, DeviceKind)> = vec![];
        for i in 0..count {
            let Ok(d) = all.Item(i) else { continue };
            let Ok(p) = d.OpenPropertyStore(STGM_READ) else { continue };
            let cid = p.GetValue(&CONTAINER_ID).ok().map(|v| v.to_string()).unwrap_or_default();
            let cid = cid.trim_matches(['{', '}']).to_ascii_lowercase();
            if cid.is_empty() {
                continue;
            }
            let Some(form) = p.GetValue(&PKEY_AudioEndpoint_FormFactor).ok().and_then(|v| u32::try_from(&v).ok()) else { continue };
            let kind = match form {
                1 | 2 => DeviceKind::Speaker,
                3 | 5 => DeviceKind::Headphones,
                _ => continue,
            };
            match out.iter_mut().find(|(c, _)| *c == cid) {
                // Speakers with a built-in mic expose both a Speakers (A2DP) and a Headset (HFP) endpoint; prefer Speaker.
                Some((_, k)) if kind == DeviceKind::Speaker => *k = DeviceKind::Speaker,
                Some(_) => {}
                None => out.push((cid, kind)),
            }
        }
        out
    }
}

#[repr(C)]
#[derive(Default)]
struct XInputBattery {
    kind: u8,
    level: u8,
}

fn xinput_fn(name: PCSTR) -> Option<unsafe extern "system" fn() -> isize> {
    static DLL: OnceLock<Option<isize>> = OnceLock::new();
    let h = (*DLL.get_or_init(|| unsafe { LoadLibraryExW(w!("xinput1_4.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok().map(|h| h.0 as isize) }))?;
    unsafe { GetProcAddress(HMODULE(h as _), name) }
}

/// Wireless XInput gamepads (e.g. Xbox Wireless Adapter or Bluetooth Xbox controllers) and their battery percentage.
fn xinput_gamepads() -> Vec<(u32, u8)> {
    let Some(f) = xinput_fn(s!("XInputGetBatteryInformation")) else { return vec![] };
    let f: unsafe extern "system" fn(u32, u8, *mut XInputBattery) -> u32 = unsafe { std::mem::transmute(f) };
    let mut out = vec![];
    for idx in 0..4u32 {
        let mut info = XInputBattery::default();
        // devType 0 = gamepad; kind 2 = alkaline, 3 = NiMH (battery-powered wireless).
        if unsafe { f(idx, 0, &mut info) } == 0 && matches!(info.kind, 2 | 3) {
            let pct = match info.level {
                0 => 5,
                1 => 25,
                2 => 65,
                _ => 100,
            };
            out.push((idx, pct));
        }
    }
    out
}

fn paired() -> Vec<Bluetooth> {
    const CONNECTED: &HSTRING = h!("System.Devices.Aep.IsConnected");
    const AEP_CONTAINER: &HSTRING = h!("System.Devices.Aep.ContainerId");
    const APPEARANCE: &HSTRING = h!("System.Devices.Aep.Bluetooth.Le.Appearance");
    const COD_MAJOR: &HSTRING = h!("System.Devices.Aep.Bluetooth.Cod.Major");
    const COD_MINOR: &HSTRING = h!("System.Devices.Aep.Bluetooth.Cod.Minor");
    const PNP_CONTAINER: &HSTRING = h!("System.Devices.ContainerId");
    const CLASS_GUID: &HSTRING = h!("System.Devices.ClassGuid");
    const BATTERY: &HSTRING = h!("{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2");
    let ask = |selector: Result<HSTRING>| -> Result<Vec<(Bluetooth, Option<GUID>, bool)>> {
        let props: windows_collections::IIterable<HSTRING> = vec![CONNECTED.clone(), AEP_CONTAINER.clone(), APPEARANCE.clone(), COD_MAJOR.clone(), COD_MINOR.clone(), BATTERY.clone()].into();
        let all = DeviceInformation::FindAllAsyncAqsFilterAndAdditionalProperties(&selector?, &props)?.join()?;
        Ok(all
            .into_iter()
            .filter_map(|d| {
                let p = d.Properties().ok()?;
                let u16_prop = |k: &HSTRING| -> Option<u16> {
                    let v = p.Lookup(k).ok()?;
                    if let Ok(r) = v.cast::<windows::Foundation::IReference<u16>>() {
                        return r.Value().ok();
                    }
                    if let Ok(r) = v.cast::<windows::Foundation::IReference<u32>>() {
                        return r.Value().ok().map(|n| n as u16);
                    }
                    v.cast::<windows::Foundation::IReference<u8>>().ok()?.Value().ok().map(u16::from)
                };
                let on = p.Lookup(CONNECTED).ok().and_then(|v| v.cast::<windows::Foundation::IReference<bool>>().ok()?.Value().ok()).unwrap_or(false);
                let cid = p.Lookup(AEP_CONTAINER).ok().and_then(|v| v.cast::<windows::Foundation::IReference<GUID>>().ok()?.Value().ok());
                let name = d.Name().ok()?.to_string();
                let mut battery = None;
                if on {
                    if let Some(v) = battery_prop(&p, BATTERY) {
                        merge_battery(&mut battery, v);
                    }
                }
                // 1. Definite Bluetooth hardware metadata (BLE Appearance, Classic CoD).
                let mut kind = u16_prop(APPEARANCE).map(bt_appearance_kind).unwrap_or(DeviceKind::Other);
                let mut locked = kind != DeviceKind::Other;
                if !locked {
                    if let Some(maj) = u16_prop(COD_MAJOR) {
                        let (ck, def) = bt_cod_kind(maj, u16_prop(COD_MINOR).unwrap_or(0));
                        if ck != DeviceKind::Other {
                            (kind, locked) = (ck, def);
                        }
                    }
                }
                // 2. Unambiguous generic words & specific product lines refine soft/missing hardware hints (e.g. speakers with HFP mic).
                if !locked {
                    let by_name = classify_generic(&name);
                    if by_name != DeviceKind::Other {
                        (kind, locked) = (by_name, true);
                    } else {
                        let by_model = classify_model(&name);
                        if by_model != DeviceKind::Other {
                            (kind, locked) = (by_model, true);
                        }
                    }
                }
                Some((Bluetooth { name, connected: on, battery, kind }, cid, locked))
            })
            .collect())
    };
    let mut out = ask(BluetoothDevice::GetDeviceSelectorFromPairingState(true)).unwrap_or_default();
    for (d, cid, locked) in ask(BluetoothLEDevice::GetDeviceSelectorFromPairingState(true)).unwrap_or_default() {
        match out.iter_mut().find(|(o, _, _)| o.name == d.name) {
            Some((o, c, l)) => {
                o.connected |= d.connected;
                if let Some(v) = d.battery {
                    merge_battery(&mut o.battery, v);
                }
                if c.is_none() {
                    *c = cid;
                }
                if !*l && (locked || o.kind == DeviceKind::Other && d.kind != DeviceKind::Other) {
                    o.kind = d.kind;
                    *l = locked;
                }
            }
            None => out.push((d, cid, locked)),
        }
    }
    // 3. Refine connected audio devices via Windows' own Audio Endpoint FormFactor (Speaker vs Headphones/Headset).
    if out.iter().any(|(d, _, locked)| d.connected && !*locked) {
        let forms = audio_form_factors();
        for (d, cid, locked) in &mut out {
            if !d.connected || *locked {
                continue;
            }
            let Some(cid_text) = cid.map(guid_text) else { continue };
            if let Some((_, fk)) = forms.iter().find(|(c, _)| c.eq_ignore_ascii_case(&cid_text)) {
                if *fk == DeviceKind::Speaker || d.kind == DeviceKind::Other {
                    d.kind = *fk;
                    if *fk == DeviceKind::Speaker {
                        *locked = true;
                    }
                }
            }
        }
    }
    // 4. Battery levels and fallback PnP device classes hang on child driver nodes sharing the same ContainerId.
    if out.iter().any(|(d, _, _)| d.connected) {
        let mut scan = |filter: &HSTRING, by_name: bool| {
            let props: windows_collections::IIterable<HSTRING> = vec![BATTERY.clone(), PNP_CONTAINER.clone(), CLASS_GUID.clone()].into();
            let op = DeviceInformation::FindAllAsyncWithKindAqsFilterAndAdditionalProperties(filter, &props, DeviceInformationKind::Device);
            let Ok(all) = op.and_then(|o| o.join()) else { return };
            for node in all {
                let Ok(p) = node.Properties() else { continue };
                let cid = p.Lookup(PNP_CONTAINER).ok().and_then(|v| v.cast::<windows::Foundation::IReference<GUID>>().ok()?.Value().ok());
                let bat = battery_prop(&p, BATTERY);
                let cls = p.Lookup(CLASS_GUID).ok().and_then(|v| v.cast::<windows::Foundation::IReference<GUID>>().ok()?.Value().ok());
                if bat.is_none() && cls.is_none() {
                    continue;
                }
                let node_lower = node.Name().ok().map(|s| s.to_string().to_lowercase()).unwrap_or_default();
                let pos = cid
                    .and_then(|g| out.iter().position(|(d, c, _)| d.connected && *c == Some(g)))
                    .or_else(|| by_name.then(|| out.iter().position(|(d, _, _)| d.connected && !d.name.is_empty() && node_lower.starts_with(&d.name.to_lowercase()))).flatten());
                if let Some(idx) = pos {
                    let (d, _, locked) = &mut out[idx];
                    if let Some(v) = bat {
                        merge_battery(&mut d.battery, v);
                    }
                    if let Some(cls) = cls.filter(|_| !*locked) {
                        let hint = class_kind(cls);
                        if kind_rank(hint) > kind_rank(d.kind) {
                            d.kind = hint;
                        }
                    }
                }
            }
        };
        scan(h!("System.Devices.DeviceInstanceId:~<\"BTH\""), true);
        scan(h!("System.Devices.DeviceInstanceId:~<\"HID\""), false);
    }
    let mut devices: Vec<Bluetooth> = out.into_iter().map(|(d, _, _)| d).filter(|d| !d.name.is_empty()).collect();
    devices.sort_by_key(|d| (!d.connected, d.name.to_lowercase()));
    devices
}

fn collect_devices(bt_on: bool) -> Vec<Bluetooth> {
    let mut out = if bt_on { paired() } else { vec![] };
    let pads = xinput_gamepads();
    let multi = pads.len() > 1;
    let mut filled = 0usize;
    for (idx, pct) in pads {
        let mut bt_pads = out.iter_mut().filter(|d| d.connected && d.kind == DeviceKind::Gamepad);
        if let Some(d) = bt_pads.nth(filled) {
            filled += 1;
            if d.battery.is_none() {
                d.battery = Some(pct);
            }
        } else {
            let name = if multi { format!("Xbox Controller {}", idx + 1) } else { "Xbox Controller".into() };
            out.push(Bluetooth { name, connected: true, battery: Some(pct), kind: DeviceKind::Gamepad });
        }
    }
    out.sort_by_key(|d| (!d.connected, d.name.to_lowercase()));
    out
}

#[repr(C)]
#[allow(dead_code)]
struct BtKsProp {
    set: GUID,
    id: u32,
    flags: u32,
}

#[interface("28f54685-06fd-11d2-b27a-00a0c9223196")]
unsafe trait BtKsControl: IUnknown {
    fn ks_property(&self, prop: *const BtKsProp, prop_len: u32, data: *mut std::ffi::c_void, data_len: u32, returned: *mut u32) -> HRESULT;
}

const BT_AUDIO: GUID = GUID::from_u128(0x7fa06c40_b8f6_4c7e_8556_e8c33a12e54d);
const CONTAINER_ID: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0x8c7ed206_3f8a_4827_b3ab_ae9e1faefc6c), pid: 2 };

fn guid_text(g: GUID) -> String {
    let d = g.data4;
    format!("{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}", g.data1, g.data2, g.data3, d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7])
}

fn bt_container(name: &str) -> Option<String> {
    const CONTAINER: &HSTRING = h!("System.Devices.Aep.ContainerId");
    let props: windows_collections::IIterable<HSTRING> = vec![CONTAINER.clone()].into();
    for selector in [BluetoothDevice::GetDeviceSelectorFromPairingState(true), BluetoothLEDevice::GetDeviceSelectorFromPairingState(true)] {
        let Ok(sel) = selector else { continue };
        let Ok(all) = DeviceInformation::FindAllAsyncAqsFilterAndAdditionalProperties(&sel, &props).and_then(|op| op.join()) else { continue };
        for d in all {
            let Ok(dev_name) = d.Name() else { continue };
            if dev_name != name {
                continue;
            }
            if let Some(g) = d.Properties().ok().and_then(|p| p.Lookup(CONTAINER).ok()).and_then(|v| v.cast::<windows::Foundation::IReference<GUID>>().ok()?.Value().ok()) {
                return Some(guid_text(g));
            }
        }
    }
    None
}

fn bt_toggle(name: &str, connect: bool) -> bool {
    let container = bt_container(name);
    let needle = name.to_lowercase();
    let friendly = PROPERTYKEY { fmtid: DEVPKEY_Device_FriendlyName.fmtid, pid: DEVPKEY_Device_FriendlyName.pid };
    unsafe {
        let Ok(e) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) else { return false };
        let Ok(all) = e.EnumAudioEndpoints(eAll, DEVICE_STATE(DEVICE_STATE_ACTIVE.0 | DEVICE_STATE_UNPLUGGED.0)) else { return false };
        let count = all.GetCount().unwrap_or(0);
        let mut seen = Vec::new();
        let mut hit = false;
        for i in 0..count {
            let Ok(d) = all.Item(i) else { continue };
            let Ok(p) = d.OpenPropertyStore(STGM_READ) else { continue };
            let cid = p.GetValue(&CONTAINER_ID).ok().map(|v| v.to_string()).unwrap_or_default();
            let cid = cid.trim_matches(['{', '}']);
            let matched = match container.as_deref() {
                Some(want) if !cid.is_empty() => cid.eq_ignore_ascii_case(want),
                _ => !needle.is_empty() && p.GetValue(&friendly).ok().is_some_and(|v| v.to_string().to_lowercase().contains(&needle)),
            };
            if !matched {
                continue;
            }
            let Ok(topo) = d.Activate::<IDeviceTopology>(CLSCTX_ALL, None) else { continue };
            let Ok(conn) = topo.GetConnector(0) else { continue };
            let Ok(raw_id) = conn.GetDeviceIdConnectedTo() else { continue };
            let id = crate::util::take(raw_id);
            if id.is_empty() || seen.contains(&id) {
                continue;
            }
            seen.push(id.clone());
            let Ok(dev) = e.GetDevice(&HSTRING::from(&id)) else { continue };
            let Ok(ks) = dev.Activate::<BtKsControl>(CLSCTX_ALL, None) else { continue };
            let prop = BtKsProp { set: BT_AUDIO, id: u32::from(!connect), flags: 1 };
            let mut returned = 0u32;
            if ks.ks_property(&prop, size_of::<BtKsProp>() as u32, std::ptr::null_mut(), 0, &mut returned).is_ok() {
                hit = true;
            }
        }
        hit
    }
}

pub fn start(post: Post<Net>) -> Sender<Cmd> {
    let (tx, rx) = channel();
    let own = tx.clone();
    crate::util::thread("network", move || {
        let send = own.clone();
        let _ = NetworkInformation::NetworkStatusChanged(&NetworkStatusChangedEventHandler::new(move |_| {
            let _ = send.send(Cmd::Refresh);
            Ok(())
        }));
        for kind in [RadioKind::WiFi, RadioKind::Bluetooth] {
            if let Some(r) = radio(kind) {
                let send = own.clone();
                let _ = r.StateChanged(&TypedEventHandler::new(move |_, _| {
                    let _ = send.send(Cmd::Refresh);
                    Ok(())
                }));
                // Keep it: the event dies with the object.
                std::mem::forget(r);
            }
        }
        watch_devices(own.clone());
        let mut net = Net::default();
        let mut pending: Option<Scan> = None;
        let mut last = None;
        let mut cmd = Cmd::Refresh;
        loop {
            let scan = matches!(cmd, Cmd::Scan);
            let devices = matches!(cmd, Cmd::Devices);
            match cmd {
                Cmd::Scanned(until) => {
                    // An answer can arrive just after its timeout, even during another scan.
                    if let Some(done) = pending.take_if(|s| s.notice.until == until) {
                        done.wlan.read(&mut net);
                    }
                }
                Cmd::WifiPower(on) => power(RadioKind::WiFi, on),
                Cmd::BluetoothPower(on) => power(RadioKind::Bluetooth, on),
                Cmd::BluetoothToggle(name, connect) => {
                    let send = own.clone();
                    crate::util::thread("bt", move || {
                        if bt_toggle(&name, connect) {
                            let _ = send.send(Cmd::Devices);
                            later(&send, 1500, Cmd::Devices);
                            later(&send, 3500, Cmd::Devices);
                            later(&send, 5500, Cmd::Devices);
                        } else {
                            crate::util::run("ms-settings:bluetooth", "", false);
                        }
                    });
                }
                Cmd::Connect(ssid, pw) => {
                    net.failed = None;
                    match Wlan::open().and_then(|w| w.connect(&ssid, pw.as_deref())) {
                        Some(forget_on_fail) => later(&own, 1500, Cmd::Check(ssid, 10, forget_on_fail)),
                        None => net.failed = Some(ssid),
                    }
                    later(&own, 2500, Cmd::Scan);
                }
                Cmd::Check(ssid, left, forget_on_fail) => {
                    if let Some(w) = Wlan::open() {
                        let on = w.list().is_ok_and(|l| l.iter().any(|w| w.ssid == ssid && w.connected));
                        if on {
                            later(&own, 0, Cmd::Scan);
                        } else if left > 0 {
                            later(&own, 1500, Cmd::Check(ssid, left - 1, forget_on_fail));
                        } else {
                            // A wrong password must not stay, or nobody would be asked for the right one.
                            if forget_on_fail {
                                w.forget(&ssid);
                            }
                            net.failed = Some(ssid);
                            later(&own, 0, Cmd::Scan);
                        }
                    }
                }
                Cmd::Disconnect => unsafe {
                    if let Some(w) = Wlan::open() {
                        WlanDisconnect(w.handle, &w.interface, None);
                    }
                },
                _ => {}
            }
            status(&mut net);
            let prev_bt = net.bluetooth;
            let on = |k| radio(k).map(|r| r.State().is_ok_and(|s| s == RadioState::On));
            (net.wifi, net.bluetooth) = (on(RadioKind::WiFi), on(RadioKind::Bluetooth));
            if net.wifi != Some(true) {
                pending = None;
            } else if scan && pending.is_none() {
                if let Some(w) = Wlan::open() {
                    w.read(&mut net);
                    if !net.blocked {
                        pending = Scan::start(w, own.clone());
                    }
                }
            }
            net.scanning = pending.is_some();
            if devices {
                net.devices = collect_devices(net.bluetooth == Some(true));
            } else if prev_bt != net.bluetooth {
                if net.bluetooth == Some(true) {
                    later(&own, 800, Cmd::Devices);
                } else {
                    net.devices = collect_devices(false);
                }
            }
            if last.as_ref() != Some(&net) {
                last = Some(net.clone());
                post(net.clone());
            }
            let Some(c) = Scan::next(&rx, pending.as_ref().map(|s| s.notice.until)) else { break };
            cmd = c;
        }
    });
    tx
}
/// Watch paired Classic and LE Bluetooth devices so connects and disconnects update immediately.
fn watch_devices(send: Sender<Cmd>) {
    const CONNECTED: &HSTRING = h!("System.Devices.Aep.IsConnected");
    let armed = Arc::new(AtomicBool::new(false));
    let props: windows_collections::IIterable<HSTRING> = vec![CONNECTED.clone()].into();
    for selector in [BluetoothDevice::GetDeviceSelectorFromPairingState(true), BluetoothLEDevice::GetDeviceSelectorFromPairingState(true)] {
        let Ok(sel) = selector else { continue };
        let Ok(w) = DeviceInformation::CreateWatcherAqsFilterAndAdditionalProperties(&sel, &props) else { continue };
        let ready = Arc::new(AtomicBool::new(false));
        let kick = || {
            let (ready, armed, send) = (ready.clone(), armed.clone(), send.clone());
            move || {
                if ready.load(Relaxed) && !armed.swap(true, Relaxed) {
                    let (armed, send) = (armed.clone(), send.clone());
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_millis(500));
                        armed.store(false, Relaxed);
                        let _ = send.send(Cmd::Devices);
                        std::thread::sleep(Duration::from_millis(1800));
                        let _ = send.send(Cmd::Devices);
                    });
                }
            }
        };
        let a = kick();
        let _ = w.Added(&TypedEventHandler::new(move |_, _| {
            a();
            Ok(())
        }));
        let u = kick();
        let _ = w.Updated(&TypedEventHandler::new(move |_, _| {
            u();
            Ok(())
        }));
        let r = kick();
        let _ = w.Removed(&TypedEventHandler::new(move |_, _| {
            r();
            Ok(())
        }));
        let _ = w.EnumerationCompleted(&TypedEventHandler::new(move |_, _| {
            ready.store(true, Relaxed);
            Ok(())
        }));
        if w.Start().is_ok() {
            // Keep it: the watcher stops when dropped.
            std::mem::forget(w);
        }
    }
}

fn later(tx: &Sender<Cmd>, ms: u64, c: Cmd) {
    let tx = tx.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(ms));
        let _ = tx.send(c);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_again_only_when_our_adapter_finishes_scanning() {
        let (tx, rx) = channel();
        let n = Notice { interface: GUID::from_u128(1), until: Instant::now(), tx };
        let notify = |interface, code: WLAN_NOTIFICATION_ACM| {
            let mut data = L2_NOTIFICATION_DATA { NotificationSource: WLAN_NOTIFICATION_SOURCE_ACM, NotificationCode: code.0 as u32, InterfaceGuid: interface, ..Default::default() };
            unsafe { scanned(&mut data, std::ptr::from_ref(&n).cast_mut().cast()) };
        };
        notify(GUID::from_u128(2), wlan_notification_acm_scan_complete);
        notify(n.interface, wlan_notification_acm_connection_complete);
        assert!(rx.try_recv().is_err());
        for code in [wlan_notification_acm_scan_complete, wlan_notification_acm_scan_fail] {
            notify(n.interface, code);
            assert!(matches!(rx.try_recv(), Ok(Cmd::Scanned(t)) if t == n.until));
        }
    }

    #[test]
    fn a_missing_notification_leaves_other_requests_free_and_still_updates_the_list() {
        let (tx, rx) = channel();
        tx.send(Cmd::Disconnect).unwrap();
        assert!(matches!(Scan::next(&rx, Some(Instant::now() + Duration::from_secs(4))), Some(Cmd::Disconnect)));
        let until = Instant::now();
        assert!(matches!(Scan::next(&rx, Some(until)), Some(Cmd::Scanned(t)) if t == until));
    }
    #[test]
    fn open_profile() {
        let p = profile_for("open", "", DOT11_AUTH_ALGO_80211_OPEN, DOT11_CIPHER_ALGO_NONE).unwrap();
        assert!(
            p.contains("<authentication>open</authentication>") && p.contains("<encryption>none</encryption>") && p.contains("<connectionMode>manual</connectionMode>") && !p.contains("sharedKey")
        );
    }
    #[test]
    fn wpa2_and_wpa_profiles() {
        let wpa2_aes = profile_for("home", "secret", DOT11_AUTH_ALGO_RSNA_PSK, DOT11_CIPHER_ALGO_CCMP).unwrap();
        assert!(
            wpa2_aes.contains("<authentication>WPA2PSK</authentication>")
                && wpa2_aes.contains("<encryption>AES</encryption>")
                && wpa2_aes.contains("<connectionMode>auto</connectionMode>")
                && wpa2_aes.contains("<keyMaterial>secret</keyMaterial>")
        );
        let wpa2_tkip = profile_for("home", "secret", DOT11_AUTH_ALGO_RSNA_PSK, DOT11_CIPHER_ALGO_TKIP).unwrap();
        assert!(wpa2_tkip.contains("<authentication>WPA2PSK</authentication>") && wpa2_tkip.contains("<encryption>TKIP</encryption>"));
        let wpa_aes = profile_for("old", "secret", DOT11_AUTH_ALGO_WPA_PSK, DOT11_CIPHER_ALGO_CCMP).unwrap();
        assert!(wpa_aes.contains("<authentication>WPAPSK</authentication>") && wpa_aes.contains("<encryption>AES</encryption>"));
        let wpa_tkip = profile_for("old", "secret", DOT11_AUTH_ALGO_WPA_PSK, DOT11_CIPHER_ALGO_TKIP).unwrap();
        assert!(wpa_tkip.contains("<authentication>WPAPSK</authentication>") && wpa_tkip.contains("<encryption>TKIP</encryption>"));
    }
    #[test]
    fn wpa3_sae_profile() {
        let p = profile_for("modern", "secret", DOT11_AUTH_ALGO_WPA3_SAE, DOT11_CIPHER_ALGO_CCMP).unwrap();
        assert!(
            p.contains("<authentication>WPA3SAE</authentication>") && p.contains("<encryption>AES</encryption>") && p.contains("<connectionMode>auto</connectionMode>") && p.contains("<sharedKey>")
        );
    }
    #[test]
    fn names_cannot_break_the_profile() {
        let p = profile_for("a<b>&\"c", "p&<w\">", DOT11_AUTH_ALGO_RSNA_PSK, DOT11_CIPHER_ALGO_CCMP).unwrap();
        assert!(p.contains("<name>a&lt;b&gt;&amp;&quot;c</name>") && p.contains("<keyMaterial>p&amp;&lt;w&quot;&gt;</keyMaterial>"));
    }
    #[test]
    fn enterprise_and_empty_password_rejected() {
        for auth in [DOT11_AUTH_ALGO_RSNA, DOT11_AUTH_ALGO_WPA, DOT11_AUTH_ALGO_WPA3, DOT11_AUTH_ALGO_WPA3_ENT, DOT11_AUTH_ALGO_WPA3_ENT_192] {
            assert!(profile_for("corp", "secret", auth, DOT11_CIPHER_ALGO_CCMP).is_none());
        }
        for auth in [DOT11_AUTH_ALGO_RSNA_PSK, DOT11_AUTH_ALGO_WPA_PSK, DOT11_AUTH_ALGO_WPA3_SAE] {
            assert!(profile_for("home", "", auth, DOT11_CIPHER_ALGO_CCMP).is_none());
        }
    }
    #[test]
    fn classifies_wireless_peripherals() {
        assert_eq!(classify_generic("AirPods Pro"), DeviceKind::Headphones);
        assert_eq!(classify_generic("Bluetooth Keyboard"), DeviceKind::Keyboard);
        assert_eq!(classify_generic("Wireless Mouse"), DeviceKind::Mouse);
        assert_eq!(classify_generic("DualSense Wireless Controller"), DeviceKind::Gamepad);
        assert_eq!(classify_generic("Unknown Gadget"), DeviceKind::Other);
        assert_eq!(classify_model("WH-1000XM5"), DeviceKind::Headphones);
        assert_eq!(classify_model("HAVIT LIFE 01T"), DeviceKind::Headphones);
        assert_eq!(classify_model("JBL Go 3"), DeviceKind::Speaker);
        assert_eq!(classify_model("JBL Flip 6"), DeviceKind::Speaker);
        assert_eq!(classify_model("JBL Tune 510BT"), DeviceKind::Headphones);
        assert_eq!(classify_model("LG XBOOM PN1"), DeviceKind::Speaker);
        assert_eq!(classify_model("Marshall Emberton II"), DeviceKind::Speaker);
        assert_eq!(classify_model("Marshall Major IV"), DeviceKind::Headphones);
        assert_eq!(classify_model("Beats Pill"), DeviceKind::Speaker);
        assert_eq!(classify_model("Beats Studio Pro"), DeviceKind::Headphones);
        assert_eq!(classify_model("Soundcore Motion+"), DeviceKind::Speaker);
        assert_eq!(classify_model("Soundcore Liberty 4"), DeviceKind::Headphones);
        assert_eq!(classify_model("MX Master 3S"), DeviceKind::Mouse);
        assert_eq!(classify_model("LEOBOG Hi8SE 5.0"), DeviceKind::Keyboard);
        assert_eq!(bt_appearance_kind(961), DeviceKind::Keyboard);
        assert_eq!(bt_appearance_kind(962), DeviceKind::Mouse);
        assert_eq!(bt_appearance_kind(964), DeviceKind::Gamepad);
        assert_eq!(bt_appearance_kind(2113), DeviceKind::Speaker);
        assert_eq!(bt_appearance_kind(2371), DeviceKind::Headphones);
        assert_eq!(bt_cod_kind(5, 0x10), (DeviceKind::Keyboard, true));
        assert_eq!(bt_cod_kind(5, 0x30), (DeviceKind::Keyboard, true));
        assert_eq!(bt_cod_kind(5, 0x20), (DeviceKind::Mouse, true));
        assert_eq!(bt_cod_kind(4, 6), (DeviceKind::Headphones, true));
        assert_eq!(bt_cod_kind(4, 5), (DeviceKind::Speaker, true));
        assert_eq!(bt_cod_kind(4, 7), (DeviceKind::Speaker, true));
        assert_eq!(bt_cod_kind(4, 2), (DeviceKind::Headphones, false));
    }
}
