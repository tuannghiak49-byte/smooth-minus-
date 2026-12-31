//! What a notification says and shows, taken from its original text (XML).

/// The words in it, one entry for each piece of text that is not empty.
pub fn lines(xml: &str) -> Vec<String> {
    let mut out = vec![];
    // Buttons and fields come after the visible part.
    let mut rest = &xml[..xml.find("</visual").unwrap_or(xml.len())];
    while let Some(i) = rest.find("<text") {
        rest = &rest[i + 5..];
        let Some(end) = end_of_tag(rest) else { break };
        let (tag, after) = (&rest[..end], &rest[end + 1..]);
        rest = after;
        if tag.ends_with('/') || !tag.is_empty() && !tag.starts_with(char::is_whitespace) {
            continue;
        }
        let Some(n) = after.find("</text") else { break };
        let words = match after[..n].trim().strip_prefix("<![CDATA[").and_then(|t| t.strip_suffix("]]>")) {
            Some(t) => t.trim().to_string(),
            None => plain(&after[..n]).trim().to_string(),
        };
        rest = &after[n..];
        if !words.is_empty() {
            // However a file ends its lines, XML has only one way.
            out.push(words.replace("\r\n", "\n"));
        }
    }
    out
}
/// A `>` inside of quotes does not end a tag.
fn end_of_tag(s: &str) -> Option<usize> {
    let mut quote = None;
    s.char_indices().find_map(|(i, c)| {
        match (quote, c) {
            (None, '>') => return Some(i),
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), _) if q == c => quote = None,
            _ => {}
        }
        None
    })
}

/// A picture shown beside the words, usually whoever wrote them.
#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub path: String,
    pub round: bool,
}

/// The picture that stands in for the app's icon, if it is a file on this PC.
pub fn face(xml: &str) -> Option<Face> {
    let mut rest = xml;
    while let Some(i) = rest.find("<image") {
        rest = &rest[i + 6..];
        let tag = &rest[..rest.find('>')?];
        if attr(tag, "placement").is_some_and(|p| p.eq_ignore_ascii_case("appLogoOverride")) {
            let path = file(&attr(tag, "src")?)?;
            return Some(Face { path, round: attr(tag, "hint-crop").is_some_and(|c| c.eq_ignore_ascii_case("circle")) });
        }
    }
    None
}

/// Whether the Windows toast XML declares an incoming call (`scenario="incomingCall"`).
pub fn incoming_call(xml: &str) -> bool {
    let Some(i) = xml.find("<toast") else { return false };
    let rest = &xml[i + 6..];
    let Some(end) = end_of_tag(rest) else { return false };
    let tag = &rest[..end];
    tag.starts_with(char::is_whitespace) && attr(tag, "scenario").is_some_and(|s| s.eq_ignore_ascii_case("incomingCall"))
}

fn call_ended(lower: &str) -> bool {
    const IGNORED_A: &[&str] = &["missed", "nhỡ", "bỏ lỡ", "lỡ cuộc gọi", "lỡ một cuộc gọi", "ended", "kết thúc", "declined", "từ chối", "canceled", "cancelled", "đã hủy", "hủy bỏ"];
    const IGNORED_B: &[&str] = &["voicemail", "thư thoại", "no answer", "không trả lời", "called you", "đã gọi"];
    IGNORED_A.iter().chain(IGNORED_B).any(|&w| lower.contains(w))
}

/// Whether notification text indicates a call has ended or been missed (used to clear an active web call pill).
pub fn is_call_ended_text(title: &str, body: &str) -> bool {
    let combined = format!("{title} {body}").to_lowercase();
    if !call_ended(&combined) {
        return false;
    }
    const WORDS: &[&str] = &["gọi", "call", "anruf", "appel", "llamada", "chiamata", "połączenie", "chamada", "вызов", "通話", "着信", "통화", "전화", "通话", "来电", "來電"];
    WORDS.iter().any(|&w| combined.contains(w))
}

/// Whether notification text (from Zalo, Messenger web, Teams, WhatsApp, etc.) describes an active incoming call.
pub fn is_call_text(title: &str, body: &str) -> bool {
    let combined = format!("{title} {body}").to_lowercase();
    if combined.trim().is_empty() || call_ended(&combined) {
        return false;
    }
    let exact = |s: &str| matches!(s.trim().to_lowercase().as_str(), "cuộc gọi" | "gọi điện" | "call" | "calling");
    if exact(title) || body.lines().any(exact) {
        return true;
    }
    const CALLS_A: &[&str] = &["đang gọi", "gọi cho bạn", "gọi video", "gọi thoại", "gọi điện", "gọi âm thanh", "đổ chuông", "cuộc gọi đến", "cuộc gọi thoại", "cuộc gọi video"];
    const CALLS_B: &[&str] = &["cuộc gọi âm thanh", "cuộc gọi từ", "cuộc gọi zalo", "cuộc gọi messenger", "cuộc gọi facebook", "cuộc gọi trên messenger", "cuộc gọi nhóm", "một cuộc gọi"];
    const CALLS_C: &[&str] = &["bắt đầu cuộc gọi", "tham gia cuộc gọi", "is calling", "calling you", "calling...", "calling…", "incoming call", "incoming video", "incoming audio"];
    const CALLS_D: &[&str] = &["incoming voice", "video call", "audio call", "voice call", "group call", "video chat", "audio chat", "started a call", "zalo call", "eingehender anruf"];
    const CALLS_E: &[&str] = &["appel entrant", "llamada entrante", "chiamata in arrivo", "połączenie przychodzące", "chamada recebida", "входящий вызов", "着信", "수신 전화", "来电", "來電"];
    CALLS_A.iter().chain(CALLS_B).chain(CALLS_C).chain(CALLS_D).chain(CALLS_E).any(|&w| combined.contains(w))
}

/// Identifies the browser family behind a notification, window, or audio session (`"edge"`, `"chrome"`, etc.).
pub fn browser_family(aumid: &str, app: &str, exe: &str) -> Option<&'static str> {
    let s = format!("{aumid} {app} {exe}").to_lowercase();
    if s.contains("msedge") || s.contains("microsoft edge") || s.contains("microsoftedge") || s.contains("microsoft.edge") {
        Some("edge")
    } else if s.contains("chrome") {
        Some("chrome")
    } else if s.contains("brave") {
        Some("brave")
    } else if s.contains("firefox") || s.contains("mozilla") {
        Some("firefox")
    } else if s.contains("opera") {
        Some("opera")
    } else if s.contains("vivaldi") {
        Some("vivaldi")
    } else if s.contains("cốc cốc") || s.contains("coccoc") || s.contains("browser.exe") {
        Some("coccoc")
    } else if s.contains("arc.exe") {
        Some("arc")
    } else {
        None
    }
}

/// Whether the sender belongs to a web browser or browser web app (Edge, Chrome, Brave, Firefox, Cốc Cốc, etc.).
pub fn is_browser_app(aumid: &str, app: &str, exe: &str) -> bool {
    browser_family(aumid, app, exe).is_some()
}

/// Whether a browser call notification/window matches a process path (`exe`) of the same browser.
pub fn same_browser(aumid: &str, app: &str, exe: &str, other_exe: &str) -> bool {
    browser_family(aumid, app, exe).is_some_and(|a| browser_family("", "", other_exe) == Some(a))
}

/// Whether a call notification likely came from a web site inside a browser (even if Windows gave a site-specific AUMID).
pub fn is_web_call_hint(aumid: &str, app: &str, exe: &str, sub: &str, link: Option<&str>) -> bool {
    if is_browser_app(aumid, app, exe) {
        return true;
    }
    if link.is_some_and(|l| l.starts_with("http://") || l.starts_with("https://")) {
        return true;
    }
    let id = aumid.to_lowercase();
    if id.starts_with("http://") || id.starts_with("https://") || id.contains("facebook.com") || id.contains("messenger.com") {
        return true;
    }
    let body = sub.to_lowercase();
    body.contains("nhấp để trả lời") || body.contains("click to answer") || body.contains("facebook.com") || body.contains("messenger.com")
}

/// Whether `exe` belongs to a desktop calling/chat app (Zalo, Messenger, Teams, WhatsApp, etc.).
pub fn is_call_app(exe: &str) -> bool {
    let e = exe.to_lowercase();
    let name = e.rsplit(['\\', '/']).next().unwrap_or("");
    const APPS: &[&str] = &["zalo", "messenger", "whatsapp", "telegram", "discord", "teams", "viber", "zoom", "skype", "phoneexperiencehost", "facetime", "line", "kakaotalk", "wechat"];
    APPS.iter().any(|&a| name.contains(a))
}

/// Whether a visible window (a chat app's call popup or a browser tab with Messenger/Facebook/Zalo) is ringing.
pub fn is_call_window(title: &str, exe: &str) -> bool {
    if !is_call_text(title, "") {
        return false;
    }
    let e = exe.to_lowercase();
    let name = e.rsplit(['\\', '/']).next().unwrap_or("");
    const BROWSERS: &[&str] = &["chrome.exe", "msedge.exe", "brave.exe", "firefox.exe", "opera.exe", "browser.exe", "vivaldi.exe", "arc.exe"];
    if BROWSERS.contains(&name) {
        let t = title.to_lowercase();
        const SERVICES: &[&str] = &["facebook", "messenger", "zalo", "whatsapp", "telegram", "discord", "teams", "meet", "zoom", "slack", "viber", "skype", "google voice"];
        return SERVICES.iter().any(|&s| t.contains(s));
    }
    is_call_app(exe)
}

/// Extract `(caller, subtitle)` from UI text elements inside a frameless call popup (e.g. Zalo PC).
pub fn extract_call_from_texts(texts: &[String]) -> Option<(String, String)> {
    let call_line = texts.iter().find(|s| is_call_text(s, ""))?;
    let mut sub = call_line.trim();
    for prefix in ["Zalo:", "Zalo -", "Messenger:", "Facebook:", "WhatsApp:", "Telegram:", "Viber:", "Teams:"] {
        if sub.len() >= prefix.len() && sub.is_char_boundary(prefix.len()) && sub[..prefix.len()].eq_ignore_ascii_case(prefix) {
            sub = sub[prefix.len()..].trim();
        }
    }
    const NOISE_A: &[&str] = &["zalo", "zalo pc", "zalopc", "zalo call", "messenger", "facebook", "whatsapp", "telegram", "discord", "teams", "viber", "zoom", "skype"];
    const NOISE_B: &[&str] = &["trả lời", "chấp nhận", "nghe máy", "từ chối", "kết thúc", "đóng", "tắt", "hủy", "bỏ qua", "tắt tiếng", "tắt mic", "thu nhỏ", "phóng to"];
    const NOISE_C: &[&str] = &["answer", "accept", "decline", "reject", "dismiss", "close", "cancel", "end", "mute", "video", "audio", "call", "calling", "ringing", "minimize", "maximize"];
    let is_noise = |s: &str| {
        let low = s.to_lowercase();
        NOISE_A.iter().chain(NOISE_B).chain(NOISE_C).any(|&n| low == n)
    };
    let caller =
        texts.iter().map(|s| s.trim()).find(|s| !s.is_empty() && *s != call_line.trim() && s.chars().count() <= 80 && s.chars().any(char::is_alphanumeric) && !is_noise(s)).unwrap_or("").to_string();
    Some((caller, sub.to_string()))
}

/// Best caller label extracted from a call window title (stripping browser suffixes like `- Google Chrome`).
pub fn call_caller(title: &str) -> String {
    const SUFFIXES_A: &[&str] = &[" - Google Chrome", " - Microsoft Edge", " - Brave", " - Mozilla Firefox", " - Opera", " - Cốc Cốc", " — Mozilla Firefox"];
    const SUFFIXES_B: &[&str] = &[" | Facebook", " | Messenger", " - Facebook", " - Messenger"];
    let mut s = title.trim();
    for &sep in SUFFIXES_A.iter().chain(SUFFIXES_B) {
        if let Some(head) = s.strip_suffix(sep) {
            s = head.trim();
        }
    }
    s.to_string()
}

/// Where a click on it leads, if that is an address anybody can open. Everything else in `launch` is
/// for the program that sent it.
pub fn link(xml: &str) -> Option<String> {
    let rest = &xml[xml.find("<toast")? + 6..];
    let tag = &rest[..end_of_tag(rest)?];
    if !tag.starts_with(char::is_whitespace) || !attr(tag, "activationType")?.eq_ignore_ascii_case("protocol") {
        return None;
    }
    attr(tag, "launch").filter(|l| is_link(l))
}
/// `ms-settings:…` or `https://…`, but no file and nothing that starts a program by its path.
fn is_link(s: &str) -> bool {
    let Some((scheme, _)) = s.split_once(':') else { return false };
    // One letter is a drive.
    let named = scheme.len() > 1 && scheme.starts_with(|c: char| c.is_ascii_alphabetic()) && scheme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    named && !["file", "shell"].iter().any(|n| scheme.eq_ignore_ascii_case(n))
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let mut at = 0;
    loop {
        let i = at + tag[at..].find(name)?;
        at = i + name.len();
        let Some(v) = tag[at..].trim_start().strip_prefix('=').map(str::trim_start) else { continue };
        if !tag[..i].ends_with(char::is_whitespace) {
            continue;
        }
        let q = v.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let v = &v[1..];
        return Some(plain(&v[..v.find(q)?]));
    }
}
fn plain(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let end = rest.find(';').unwrap_or(0);
        let c = match rest.get(1..end).unwrap_or("") {
            "quot" => Some('"'),
            "apos" => Some('\''),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "amp" => Some('&'),
            n => n.strip_prefix('#').and_then(|n| n.strip_prefix(['x', 'X']).map_or_else(|| n.parse().ok(), |h| u32::from_str_radix(h, 16).ok())).and_then(char::from_u32),
        };
        // Whatever it is instead stays as it is.
        out.push(c.unwrap_or('&'));
        rest = &rest[if c.is_some() { end + 1 } else { 1 }..];
    }
    out + rest
}
/// `C:\…` or `file:///C:/…`. Whatever would have to be fetched is left alone.
fn file(src: &str) -> Option<String> {
    let p = match src.get(..5) {
        Some(f) if f.eq_ignore_ascii_case("file:") => decode(src[5..].trim_start_matches('/')),
        _ => src.to_string(),
    };
    let p = p.replace('/', "\\");
    let b = p.as_bytes();
    (b.len() > 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\').then_some(p)
}
fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = vec![];
    let mut i = 0;
    while i < b.len() {
        match (b[i], s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())) {
            (b'%', Some(c)) => {
                out.push(c);
                i += 3;
            }
            (c, _) => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_the_words() {
        let xml = &r#"<toast launch="a>b"><visual><binding template="ToastGeneric"><text hint-maxLines="1"> Ola &amp; Jan </text><text/><text></text>
            <image src="x"/><group><subgroup><text id='2' lang="a>b">1 &lt; 2 &#380;&#x142;&nbsp;</text></subgroup></group><text><![CDATA[a & b]]></text><text>c{end}d</text></binding></visual>
            <actions><input id="r" type="text"/><action content="x"/><text>no</text></actions></toast>"#
            .replace("{end}", "\r\n");
        assert_eq!(lines(xml), ["Ola & Jan", "1 < 2 żł&nbsp;", "a & b", "c\nd"]);
        for x in ["", "<text", "<text>", "<text>ą", "<texts>a</texts>", "<text a=\"", "<toast><visual/></toast>", "&", "<text>&</text"] {
            assert!(lines(x).iter().all(|l| l == "&"), "{x}");
        }
    }
    #[test]
    fn finds_who_wrote() {
        let f = |p: &str, round| Some(Face { path: p.into(), round });
        assert_eq!(face(r#"<toast><image placement="hero" src="C:\a.png"/><image placement="appLogoOverride" hint-crop="circle" src="C:\b &amp; c.png"/></toast>"#), f(r"C:\b & c.png", true));
        assert_eq!(face("<image src='file:///C%3A%5CTemp%5Cz%C4%85b.png' placement = 'appLogoOverride'/>"), f(r"C:\Temp\ząb.png", false));
        assert_eq!(face(r#"<image id="1" placement="appLogoOverride" src="C:\Temp/x"/>"#), f(r"C:\Temp\x", false));
    }
    #[test]
    fn finds_where_a_click_leads() {
        let to = |l: &str| Some(l.to_string());
        assert_eq!(link(r#"<toast activationType="protocol" launch="ms-settings:printers"><visual/></toast>"#), to("ms-settings:printers"));
        assert_eq!(link("<?xml version='1.0'?><toast launch='https://example.com/?a=1&amp;b=>' scenario='reminder' activationType = 'Protocol'/>"), to("https://example.com/?a=1&b=>"));
        for x in [
            "",
            "<toast",
            "<toast>",
            "<toasts activationType=\"protocol\" launch=\"a-b:c\"/>",
            // Only the program itself knows what this means.
            r#"<toast launch="ms-settings:printers"/>"#,
            r#"<toast activationType="foreground" launch="ms-settings:printers"/>"#,
            r#"<toast activationType="protocol"/>"#,
            // A button leads somewhere else than the notification.
            r#"<toast><actions><action activationType="protocol" launch="ms-settings:printers"/></actions></toast>"#,
            // Nothing that would start a program or open a file.
            r#"<toast activationType="protocol" launch=""/>"#,
            r#"<toast activationType="protocol" launch="calc.exe"/>"#,
            r#"<toast activationType="protocol" launch="C:\Windows\notepad.exe"/>"#,
            r#"<toast activationType="protocol" launch="\\server\a.exe"/>"#,
            r#"<toast activationType="protocol" launch="File:///C:/Windows/notepad.exe"/>"#,
            r#"<toast activationType="protocol" launch="shell:AppsFolder\x"/>"#,
            r#"<toast activationType="protocol" launch=" ms-settings:printers"/>"#,
            r#"<toast activationType="protocol" launch="1a:b"/>"#,
        ] {
            assert_eq!(link(x), None, "{x}");
        }
    }
    #[test]
    fn detects_incoming_calls_without_false_positives() {
        assert!(incoming_call(r#"<toast scenario="incomingCall"><visual/></toast>"#));
        assert!(!incoming_call(r#"<toast scenario="reminder"><visual/></toast>"#));
        assert!(is_call_text("Nguyễn Văn A", "đang gọi cho bạn trên Messenger"));
        assert!(is_call_text("Zalo", "Cuộc gọi video đến từ Minh"));
        assert!(is_call_text("John Doe", "is calling you"));
        assert!(!is_call_text("Nguyễn Văn A", "Cuộc gọi nhỡ"));
        assert!(!is_call_text("Messenger", "You missed a call from John"));
        assert!(!is_call_text("Zalo", "Minh đã gọi cho bạn"));
        assert!(is_call_window("Nguyễn Văn A đang gọi... | Facebook - Google Chrome", r"C:\Program Files\Google\Chrome\Application\chrome.exe"));
        assert!(is_call_window("Zalo Call", r"C:\Users\me\AppData\Local\Programs\Zalo\Zalo.exe"));
        assert!(!is_call_window("Incoming call prank - YouTube - Google Chrome", r"C:\Program Files\Google\Chrome\Application\chrome.exe"));
        assert_eq!(call_caller("Nguyễn Văn A đang gọi... | Facebook - Google Chrome"), "Nguyễn Văn A đang gọi...");
        let zalo_dom: Vec<String> = ["×", "Ntn", "Zalo: Cuộc gọi thoại đến", "Từ chối", "Trả lời"].into_iter().map(String::from).collect();
        assert_eq!(extract_call_from_texts(&zalo_dom), Some(("Ntn".into(), "Cuộc gọi thoại đến".into())));
        assert!(is_call_ended_text("Messenger", "Cuộc gọi nhỡ từ Minh"));
        assert!(is_call_ended_text("Facebook", "You missed a call from John"));
        assert!(!is_call_ended_text("Messenger", "Minh đang gọi cho bạn"));
        assert!(is_call_text("Cuộc gọi đến", "Đỗ đang gọi bạn. Hãy nhấp để trả lời."));
        assert!(is_call_text("Ntn", "Ntn gọi video cho bạn"));
        assert!(is_call_text("Ntn", "Ntn đã bắt đầu một cuộc gọi"));
        assert!(is_call_text("Ntn", "Video call\nfacebook.com"));
        assert!(!is_call_text("Messenger", "Bạn đã bỏ lỡ cuộc gọi từ Minh"));
        assert!(is_call_ended_text("Cuộc gọi nhỡ", "Bạn đã lỡ một cuộc gọi từ Quyên Đỗ"));
        assert!(is_browser_app("MSEdge", "Microsoft Edge", ""));
        assert!(is_browser_app("Microsoft.MicrosoftEdge.Stable_8wekyb3d8bbwe!App", "", ""));
        assert!(same_browser("Microsoft.MicrosoftEdge.Stable_8wekyb3d8bbwe!App", "", "", r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"));
        assert!(same_browser("MSEdge", "Microsoft Edge", "", r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"));
        assert!(!same_browser("MSEdge", "Microsoft Edge", "", r"C:\Program Files\Google\Chrome\Application\chrome.exe"));
        assert!(is_web_call_hint("https://www.facebook.com", "Facebook", "", "Đỗ đang gọi bạn. Hãy nhấp để trả lời.", None));
        assert!(!is_browser_app("Zalo", "Zalo", r"C:\Users\me\AppData\Local\Programs\Zalo\Zalo.exe"));
    }

    #[test]
    fn leaves_the_rest_alone() {
        for x in [
            "",
            "<image",
            "<image >",
            r#"<image src="C:\a.png"/>"#,
            r#"<image placement="appLogoOverride" src="https://example.com/a.png"/>"#,
            r#"<image placement="appLogoOverride" src="ms-appx:///a.png"/>"#,
            r#"<image placement="appLogoOverride" src="\\server\a.png"/>"#,
            r#"<image placement="appLogoOverride" xsrc="C:\a.png"/>"#,
            "<image placement=\"appLogoOverride\" src=\"ą",
        ] {
            assert_eq!(face(x), None, "{x}");
        }
    }
}
