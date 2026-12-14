//! 선택 기능: Antigravity 한도 보기. 기본은 꺼짐이다.
//! Antigravity는 한도를 파일에 남기지 않는다. 켜면 이 컴퓨터에서 실행 중인 Antigravity에
//! 로컬 주소(127.0.0.1)로 남은 한도를 묻는다. Antigravity 화면이 보여 주는 것과 같은 값이다.
//! - 구글 로그인 정보는 읽지 않는다. Antigravity가 실행 중에 적어 두는 로컬 접속 정보
//!   (`~/.gemini/antigravity/daemon/hub_<pid>.json`의 포트와 접속 값)만 요청을 보낼 때 읽고, 저장하거나 기록에 남기지 않는다.
//! - 요청은 이 컴퓨터 밖으로 나가지 않는다(주소는 코드에 고정, 프록시도 거치지 않는다).
//! - 한도 요약만 묻는다. 계정 이름·메일이 함께 오는 다른 조회는 쓰지 않는다.
//! - 구글이 공개한 방법이 아니라 업데이트로 바뀌거나 막힐 수 있고, Antigravity가 꺼져 있으면 값을 받지 못한다.

use crate::usage::{self, LimitWindow};
use serde_json::Value;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};

const ENDPOINT: &str = "/exa.language_server_pb.LanguageServerService/RetrieveUserQuotaSummary";
/// 로컬 조회라 가볍지만, 화면 갱신(20초)마다 묻지는 않는다.
const INTERVAL: i64 = 60;
/// 한 번에 살펴볼 접속 정보 파일 수(꺼진 실행분의 파일이 남아 있을 수 있다).
const MAX_HUBS: usize = 3;
const LABEL_MAX: usize = 24;
/// 읽을 파일과 응답의 크기 상한. 정상 값은 훨씬 작다(접속 정보 200바이트 안팎, 응답 수 KB).
const FLAG_MAX: u64 = 4 * 1024;
const HUB_MAX: u64 = 16 * 1024;
const BODY_MAX: u64 = 256 * 1024;
/// 접속 정보 폴더에서 살펴볼 항목 수, 응답에서 읽을 묶음·한도 수의 상한.
const DIR_MAX: usize = 256;
const GROUP_MAX: usize = 8;
const BUCKET_MAX: usize = 8;

const NOT_RUNNING: &str = "Antigravity를 켜면 한도가 보여요.";
const CHANGED: &str = "Antigravity의 응답 형식이 바뀐 것 같아요. 한도를 읽지 못했어요.";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Limits {
    pub observed_at: i64,
    pub primary: Option<LimitWindow>,
    pub secondary: Option<LimitWindow>,
    pub more: Vec<LimitWindow>,
}

fn flag_path(home: &Path) -> PathBuf {
    home.join(".deskdusk").join("antigravity-quota.json")
}

/// 안내(비공개 방법, 약관에 명시 없음)에 동의한 판. 안내 내용이 크게 바뀌면 올려서 다시 동의받는다.
const ACK: i64 = 1;

/// 작은 일반 파일만 읽는다. 링크, 이름 붙은 파이프(열면 멈춘다), 폴더, 상한보다 큰 파일,
/// (맥·리눅스에서) 홈 폴더 주인과 주인이 다른 파일은 읽지 않는다.
fn read_small(path: &Path, owner: &Path, max: u64) -> Option<String> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.file_type().is_file() || meta.len() > max {
        return None;
    }
    let file = std::fs::File::open(path).ok()?;
    // 확인과 열기 사이에 바뀌었을 수 있으니 연 파일로 한 번 더 본다.
    let opened = file.metadata().ok()?;
    if !opened.is_file() || opened.len() > max {
        return None;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if std::fs::metadata(owner).ok()?.uid() != opened.uid() {
            return None;
        }
    }
    #[cfg(not(unix))]
    let _ = owner;
    let mut text = String::new();
    file.take(max + 1).read_to_string(&mut text).ok()?;
    (text.len() as u64 <= max).then_some(text)
}

pub fn is_on_at(home: &Path) -> bool {
    read_small(&flag_path(home), home, FLAG_MAX).and_then(|s| serde_json::from_str::<Value>(&s).ok()).is_some_and(|v| v["on"] == true && v["ack"].as_i64().unwrap_or(0) >= ACK)
}

pub fn set_on_at(home: &Path, on: bool) -> Result<(), String> {
    let p = flag_path(home);
    let dir = p.parent().ok_or("설정 폴더를 찾지 못했어요.")?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    // 설정 폴더가 링크면 쓰지 않는다. 파일은 새로 만들어 이름을 바꿔 끼운다:
    // 원래 자리에 링크가 놓여 있어도 그 링크가 가리키는 다른 파일을 덮어쓰지 않는다.
    if !std::fs::symlink_metadata(dir).map_err(|e| e.to_string())?.file_type().is_dir() {
        return Err("설정 폴더가 올바르지 않아요.".into());
    }
    let tmp = dir.join(format!(".antigravity-quota.{}.tmp", std::process::id()));
    let _ = std::fs::remove_file(&tmp);
    let body = if on { format!(r#"{{"on":true,"ack":{ACK}}}"#) } else { r#"{"on":false}"#.to_string() };
    let written = std::fs::OpenOptions::new().write(true).create_new(true).open(&tmp).and_then(|mut f| f.write_all(body.as_bytes())).and_then(|_| std::fs::rename(&tmp, &p));
    if written.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    written.map_err(|e| e.to_string())
}

pub fn is_on() -> bool {
    is_on_at(&usage::home())
}

pub fn set_on(on: bool) -> Result<bool, String> {
    set_on_at(&usage::home(), on)?;
    // 켜고 끌 때는 기억해 둔 결과를 버려 바로 다시 묻게 한다(끈 뒤에 옛 값이 남지 않게).
    *state().lock().unwrap_or_else(|e| e.into_inner()) = State::default();
    Ok(on)
}

/// 한도 기간 이름을 분으로. 모르는 이름은 버린다(잘못된 이름표로 보여 주지 않는다).
fn minutes_of(window: &str) -> Option<i64> {
    let w = window.to_ascii_lowercase();
    if w.contains("week") {
        Some(10080)
    } else if w.contains("month") {
        Some(43200)
    } else if w.contains("5h") || w.contains("five") || w.contains("hour") || w.contains("session") {
        Some(300)
    } else if w.contains("daily") || w.contains("day") {
        Some(1440)
    } else {
        None
    }
}

/// 묶음 이름을 화면용으로 줄인다(「Gemini Models」 → 「Gemini」).
fn short_name(name: &str) -> String {
    let n = name.trim();
    let n = n.strip_suffix(" Models").or_else(|| n.strip_suffix(" models")).unwrap_or(n);
    n.chars().filter(|c| !c.is_control()).take(LABEL_MAX).collect()
}

fn bucket(b: &Value, label: Option<String>) -> Option<LimitWindow> {
    let minutes = minutes_of(b["window"].as_str()?)?;
    let resets_at = b["resetTime"].as_str().and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok()).map(|d| d.timestamp()).unwrap_or(0);
    // 이런 응답은 값이 0인 항목을 빼고 보낸다. 초기화 시각은 있는데 남은 비율이 없으면 다 쓴 것으로 본다.
    let remaining = match b.get("remainingFraction") {
        Some(v) => v.as_f64()?,
        None if resets_at > 0 => 0.0,
        None => return None,
    };
    if !remaining.is_finite() {
        return None;
    }
    Some(LimitWindow { used_percent: ((1.0 - remaining) * 100.0).clamp(0.0, 100.0), window_minutes: minutes, resets_at, label })
}

/// 응답을 한도 창으로 바꾼다. 문서화된 형식이 아니라, 아는 모양만 골라 조심스럽게 읽는다.
/// 모델 묶음이 하나면 이름 없이(5시간·주간), 여럿이면 묶음 이름을 붙여 보여 준다.
pub fn parse(v: &Value, now: i64) -> Option<Limits> {
    let groups = v["response"]["groups"].as_array()?;
    // 묶음과 한도 수에 상한을 둔다(정상 응답은 묶음 한두 개, 한도 한두 개).
    let groups: Vec<&Value> = groups.iter().take(GROUP_MAX).filter(|g| g["buckets"].as_array().is_some_and(|b| !b.is_empty())).collect();
    let mut out = Limits { observed_at: now, ..Default::default() };
    let many = groups.len() > 1;
    for g in groups {
        let name = g["displayName"].as_str().map(short_name).filter(|s| !s.is_empty());
        for b in g["buckets"].as_array().into_iter().flatten().take(BUCKET_MAX) {
            if many {
                // 이름이 없는 묶음은 무엇의 한도인지 알 수 없어 건너뛴다.
                let Some(name) = name.clone() else { continue };
                out.more.extend(bucket(b, Some(name)));
            } else if let Some(w) = bucket(b, None) {
                match w.window_minutes {
                    300 if out.primary.is_none() => out.primary = Some(w),
                    10080 if out.secondary.is_none() => out.secondary = Some(w),
                    _ => out.more.push(w),
                }
            }
        }
    }
    (out.primary.is_some() || out.secondary.is_some() || !out.more.is_empty()).then_some(out)
}

/// 실행 중인 Antigravity가 적어 둔 로컬 접속 정보(포트, 접속 값). 최근에 바뀐 파일부터.
/// 값은 요청에만 쓰고 어디에도 남기지 않는다. 모양이 이상한 값은 버린다.
fn hubs_at(home: &Path) -> Vec<Hub> {
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    for root in crate::antigravity::roots_at(home) {
        let Ok(dir) = std::fs::read_dir(root.join("daemon")) else { continue };
        for e in dir.flatten().take(DIR_MAX) {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("hub_") && name.ends_with(".json") {
                let at = e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
                files.push((at, e.path()));
            }
        }
    }
    files.sort_by(|a, b| b.0.cmp(&a.0));
    files.into_iter().take(MAX_HUBS).filter_map(|(_, p)| hub_of(&read_small(&p, home, HUB_MAX)?)).collect()
}

/// 접속 정보 한 건: 포트, 접속 값, 그 값을 적어 둔 프로세스 번호.
#[derive(Clone, Debug, PartialEq)]
struct Hub {
    port: u16,
    token: String,
    pid: u32,
}

/// 프로세스 이름이 Antigravity의 것인지. 꺼진 실행분의 파일이 남아 있을 때
/// 그 포트를 차지한 다른 프로그램에 접속 값을 보내지 않으려고 본다.
/// 이름만 보는 것이라 상대를 증명하지는 못한다(같은 이름을 쓰는 프로그램은 거르지 못한다).
fn name_ok(name: &str) -> bool {
    // 경로가 아니라 실행 파일 이름만 본다(폴더 이름에 같은 글자가 들어 있는 다른 프로그램을 거른다).
    let n = name.rsplit(['/', '\\']).next().unwrap_or(name).to_ascii_lowercase();
    n.contains("antigravity") || n.contains("language_server")
}

/// 실행 중인 프로세스의 이름. 없거나 알 수 없으면 None(그러면 접속 값을 보내지 않는다).
fn proc_name(pid: u32) -> Option<String> {
    #[cfg(not(target_os = "windows"))]
    let out = Command::new("/bin/ps").args(["-p", &pid.to_string(), "-o", "comm="]).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    #[cfg(target_os = "windows")]
    let out = {
        use std::os::windows::process::CommandExt;
        Command::new("tasklist").args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"]).stdin(Stdio::null()).stderr(Stdio::null()).creation_flags(0x0800_0000).output().ok()?
    };
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && !text.is_empty()).then_some(text)
}

fn hub_of(json: &str) -> Option<Hub> {
    let v: Value = serde_json::from_str(json).ok()?;
    let port = u16::try_from(v["httpPort"].as_u64()?).ok().filter(|p| *p >= 1024)?;
    let token = v["csrfToken"].as_str()?;
    // 요청 설정에 그대로 들어가므로 글자 종류와 길이를 좁게 제한한다.
    let ok = !token.is_empty() && token.len() <= 128 && token.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    let pid = u32::try_from(v["pid"].as_u64()?).ok().filter(|p| *p > 1)?;
    ok.then(|| Hub { port, token: token.to_string(), pid })
}

/// 로컬 Antigravity에 묻는다. 주소는 항상 이 컴퓨터(127.0.0.1)이고 프록시를 거치지 않는다.
/// 접속 값이 명령줄에 드러나지 않도록 curl 설정을 표준 입력으로 넘긴다.
/// `-q`(맨 앞)로 사용자의 curl 기본 설정을 읽지 않게 하고, http만 쓰며 다른 주소로 따라가지 않는다.
fn request(port: u16, token: &str) -> Result<(u16, String), String> {
    let mut cmd = Command::new("curl");
    cmd.args(["-q", "-sS", "--max-time", "3", "--noproxy", "*", "--proto", "=http", "--max-redirs", "0", "--max-filesize", &BODY_MAX.to_string(), "-w", "\n%{http_code}", "-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let mut child = cmd.spawn().map_err(|e| e.to_string())?;
    let config = format!("url = \"http://127.0.0.1:{port}{ENDPOINT}\"\nrequest = \"POST\"\nheader = \"Content-Type: application/json\"\nheader = \"Connect-Protocol-Version: 1\"\nheader = \"X-Codeium-Csrf-Token: {token}\"\ndata = \"{{}}\"\n");
    child.stdin.take().ok_or("요청을 보내지 못했어요.")?.write_all(config.as_bytes()).map_err(|e| e.to_string())?;
    // 응답은 상한까지만 읽는다. 넘으면 curl을 끝내고 버린다.
    let mut raw = Vec::new();
    let read = child.stdout.take().ok_or("응답을 읽지 못했어요.")?.take(BODY_MAX + 1).read_to_end(&mut raw);
    let too_big = raw.len() as u64 > BODY_MAX;
    if too_big || read.is_err() {
        let _ = child.kill();
    }
    let _ = child.wait();
    read.map_err(|e| e.to_string())?;
    if too_big {
        return Err("응답이 너무 커요.".into());
    }
    let text = String::from_utf8_lossy(&raw).to_string();
    let (body, code) = text.rsplit_once('\n').unwrap_or((text.as_str(), "0"));
    Ok((code.trim().parse().unwrap_or(0), body.to_string()))
}

fn fetch(home: &Path, now: i64) -> Result<Limits, String> {
    let mut answered = false;
    for hub in hubs_at(home) {
        // 접속 정보를 적은 프로세스가 지금도 Antigravity로 살아 있을 때만 접속 값을 보낸다.
        if !proc_name(hub.pid).is_some_and(|n| name_ok(&n)) {
            continue;
        }
        let Ok((200, body)) = request(hub.port, &hub.token) else { continue };
        answered = true;
        if let Some(l) = serde_json::from_str::<Value>(&body).ok().and_then(|v| parse(&v, now)) {
            return Ok(l);
        }
    }
    Err(if answered { CHANGED } else { NOT_RUNNING }.to_string())
}

#[derive(Default)]
struct State {
    next_at: i64,
    last: Option<Limits>,
    note: Option<String>,
}

fn state() -> &'static Mutex<State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(State::default()))
}

/// 켜져 있으면 (마지막으로 받은 값, 안내 문구)를 돌려준다. 1분에 한 번만 실제로 묻는다.
/// Antigravity가 꺼져 있으면 마지막 값을 그대로 두고 안내만 붙인다.
pub fn current(home: &Path, now: i64) -> Option<(Option<Limits>, Option<String>)> {
    if !is_on_at(home) {
        return None;
    }
    let mut s = state().lock().unwrap_or_else(|e| e.into_inner());
    if now >= s.next_at {
        match fetch(home, now) {
            Ok(l) => {
                s.last = Some(l);
                s.note = None;
            }
            Err(msg) => s.note = Some(msg),
        }
        s.next_at = now + INTERVAL;
    }
    Some((s.last.clone(), s.note.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn at(s: &str) -> i64 {
        chrono::DateTime::parse_from_rfc3339(s).unwrap().timestamp()
    }

    #[test]
    fn 묶음이_하나면_이름_없이_주간_한도로_읽는다() {
        // 2.39.0에서 실제로 받은 응답과 같은 모양(값은 지어냄)
        let v = json!({"response": {"groups": [{"displayName": "Gemini Models", "description": "x", "buckets": [
            {"bucketId": "gemini-weekly", "displayName": "Weekly Limit Remaining", "window": "weekly", "remainingFraction": 0.75, "resetTime": "2026-12-18T06:26:54Z"}
        ]}], "description": "y"}});
        let l = parse(&v, 100).unwrap();
        assert_eq!(l.observed_at, 100);
        assert_eq!(l.primary, None);
        let w = l.secondary.unwrap();
        assert_eq!((w.used_percent, w.window_minutes, w.resets_at, w.label), (25.0, 10080, at("2026-12-18T06:26:54Z"), None));
        assert!(l.more.is_empty());
    }

    #[test]
    fn 묶음이_여럿이면_묶음_이름을_붙인다() {
        let v = json!({"response": {"groups": [
            {"displayName": "Gemini Models", "buckets": [
                {"window": "5h", "remainingFraction": 0.5, "resetTime": "2026-12-11T12:00:00Z"},
                {"window": "weekly", "remainingFraction": 0.9, "resetTime": "2026-12-18T06:00:00Z"}]},
            {"displayName": "Claude and GPT Models", "buckets": [
                {"window": "weekly", "resetTime": "2026-12-18T06:00:00Z"}]},
            {"buckets": [{"window": "weekly", "remainingFraction": 0.1}]},
            {"displayName": "Empty", "buckets": []}
        ]}});
        let l = parse(&v, 1).unwrap();
        assert_eq!((l.primary.clone(), l.secondary.clone()), (None, None));
        let got: Vec<_> = l.more.iter().map(|w| (w.label.clone().unwrap(), w.window_minutes, w.used_percent.round() as i64)).collect();
        // 남은 비율이 빠진 항목은 다 쓴 것(100%), 이름 없는 묶음은 건너뜀
        assert_eq!(got, vec![("Gemini".to_string(), 300, 50), ("Gemini".to_string(), 10080, 10), ("Claude and GPT".to_string(), 10080, 100)]);
    }

    #[test]
    fn 모르는_모양은_읽지_않는다() {
        assert_eq!(parse(&json!({}), 1), None);
        assert_eq!(parse(&json!({"response": {"groups": "x"}}), 1), None);
        assert_eq!(parse(&json!({"response": {"groups": [{"buckets": [{"window": "mystery", "remainingFraction": 0.5}]}]}}), 1), None);
        // 남은 비율도 초기화 시각도 없으면 한도 값으로 보지 않는다
        assert_eq!(parse(&json!({"response": {"groups": [{"buckets": [{"window": "weekly"}]}]}}), 1), None);
        assert_eq!(parse(&json!({"response": {"groups": [{"buckets": [{"window": "weekly", "remainingFraction": "많음"}]}]}}), 1), None);
        // 범위를 벗어난 비율은 0~100으로 자른다
        let l = parse(&json!({"response": {"groups": [{"buckets": [{"window": "weekly", "remainingFraction": 1.7}]}]}}), 1).unwrap();
        assert_eq!(l.secondary.unwrap().used_percent, 0.0);
    }

    #[test]
    fn 접속_정보는_모양이_맞을_때만_쓴다() {
        // 지어낸 값(실제 접속 값이 아니다)
        let made_up = "0a1b-2c3d_EF";
        assert_eq!(hub_of(r#"{"httpPort": 51234, "httpsPort": 51235, "csrfToken": "0a1b-2c3d_EF", "pid": 4242}"#), Some(Hub { port: 51234, token: made_up.to_string(), pid: 4242 }));
        // 프로세스 번호가 없거나 이상하면 버린다(살아 있는지 확인할 수 없다)
        assert_eq!(hub_of(r#"{"httpPort": 51234, "csrfToken": "abc"}"#), None);
        assert_eq!(hub_of(r#"{"httpPort": 51234, "csrfToken": "abc", "pid": 1}"#), None);
        assert_eq!(hub_of(r#"{"httpPort": 51234, "csrfToken": "abc", "pid": -5}"#), None);
        // 요청 설정을 깨뜨릴 수 있는 글자, 빈 값, 너무 긴 값, 범위 밖 포트는 버린다
        assert_eq!(hub_of(r#"{"httpPort": 51234, "csrfToken": "a\"\nurl = \"http://example.com", "pid": 4242}"#), None);
        assert_eq!(hub_of(r#"{"httpPort": 51234, "csrfToken": "", "pid": 4242}"#), None);
        assert_eq!(hub_of(&format!(r#"{{"httpPort": 51234, "csrfToken": "{}", "pid": 4242}}"#, "a".repeat(129))), None);
        assert_eq!(hub_of(r#"{"httpPort": 80, "csrfToken": "abc", "pid": 4242}"#), None);
        assert_eq!(hub_of(r#"{"httpPort": 70000, "csrfToken": "abc", "pid": 4242}"#), None);
        assert_eq!(hub_of(r#"{"httpPort": "51234", "csrfToken": "abc", "pid": 4242}"#), None);
        assert_eq!(hub_of("not json"), None);
    }

    #[test]
    fn 켜기는_동의한_판이_맞을_때만_켜진_것으로_본다() {
        let home = std::env::temp_dir().join(format!("deskdusk-agq-flag-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        assert!(!is_on_at(&home));
        set_on_at(&home, true).unwrap();
        assert!(is_on_at(&home));
        std::fs::write(flag_path(&home), r#"{"on":true}"#).unwrap();
        assert!(!is_on_at(&home));
        std::fs::write(flag_path(&home), r#"{"on":true,"ack":0}"#).unwrap();
        assert!(!is_on_at(&home));
        set_on_at(&home, false).unwrap();
        assert!(!is_on_at(&home));
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn 큰_파일과_링크와_파이프는_읽지_않는다() {
        let home = std::env::temp_dir().join(format!("deskdusk-agq-small-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let daemon = home.join(".gemini").join("antigravity").join("daemon");
        std::fs::create_dir_all(&daemon).unwrap();
        let good = r#"{"httpPort": 51234, "csrfToken": "abc", "pid": 4242}"#;
        // 정상 파일은 읽는다
        std::fs::write(daemon.join("hub_1.json"), good).unwrap();
        assert_eq!(hubs_at(&home).len(), 1);
        // 상한보다 큰 파일은 버린다(내용이 맞는 모양이어도)
        std::fs::write(daemon.join("hub_1.json"), format!("{good}{}", " ".repeat(HUB_MAX as usize))).unwrap();
        assert_eq!(hubs_at(&home), vec![]);
        std::fs::remove_file(daemon.join("hub_1.json")).unwrap();
        #[cfg(unix)]
        {
            // 링크는 따라가지 않는다
            std::fs::write(home.join("elsewhere.json"), good).unwrap();
            std::os::unix::fs::symlink(home.join("elsewhere.json"), daemon.join("hub_2.json")).unwrap();
            assert_eq!(hubs_at(&home), vec![]);
            std::fs::remove_file(daemon.join("hub_2.json")).unwrap();
            // 이름 붙은 파이프는 열지 않는다(열면 멈춘다)
            let fifo = daemon.join("hub_3.json");
            if Command::new("mkfifo").arg(&fifo).status().is_ok_and(|s| s.success()) {
                assert_eq!(hubs_at(&home), vec![]);
            }
        }
        // 켜기 파일도 같은 제한을 받는다
        std::fs::create_dir_all(home.join(".deskdusk")).unwrap();
        std::fs::write(flag_path(&home), format!(r#"{{"on":true,"ack":1}}{}"#, " ".repeat(FLAG_MAX as usize))).unwrap();
        assert!(!is_on_at(&home));
        let _ = std::fs::remove_dir_all(&home);
    }

    #[cfg(unix)]
    #[test]
    fn 켜기_파일_자리에_링크가_있어도_가리키는_파일을_덮어쓰지_않는다() {
        let home = std::env::temp_dir().join(format!("deskdusk-agq-link-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(home.join(".deskdusk")).unwrap();
        let victim = home.join("victim.txt");
        std::fs::write(&victim, "소중한 내용").unwrap();
        std::os::unix::fs::symlink(&victim, flag_path(&home)).unwrap();
        // 링크로 된 켜기 파일은 켜진 것으로 읽지 않는다
        assert!(!is_on_at(&home));
        set_on_at(&home, true).unwrap();
        assert_eq!(std::fs::read_to_string(&victim).unwrap(), "소중한 내용");
        // 링크는 일반 파일로 바뀌고 정상적으로 켜진다
        assert!(std::fs::symlink_metadata(flag_path(&home)).unwrap().file_type().is_file());
        assert!(is_on_at(&home));
        // 임시 파일을 남기지 않는다
        assert_eq!(std::fs::read_dir(home.join(".deskdusk")).unwrap().count(), 1);
        // 설정 폴더 자체가 링크면 쓰지 않는다
        let home2 = std::env::temp_dir().join(format!("deskdusk-agq-link2-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home2);
        std::fs::create_dir_all(home2.join("real")).unwrap();
        std::os::unix::fs::symlink(home2.join("real"), home2.join(".deskdusk")).unwrap();
        assert!(set_on_at(&home2, true).is_err());
        assert_eq!(std::fs::read_dir(home2.join("real")).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(&home);
        let _ = std::fs::remove_dir_all(&home2);
    }

    #[test]
    fn 살아_있는_antigravity_프로세스에만_접속_값을_보낸다() {
        assert!(name_ok("/Applications/Antigravity.app/Contents/Resources/bin/language_server"));
        assert!(name_ok("\"language_server_windows_x64.exe\",\"4242\",\"Console\""));
        assert!(name_ok("/Applications/Antigravity.app/Contents/MacOS/Antigravity"));
        assert!(!name_ok("/usr/bin/python3"));
        assert!(!name_ok("/tmp/antigravity-tools/language_server_fake/python3"));
        assert!(!name_ok(""));
        // 없는 프로세스는 이름을 얻지 못한다
        assert_eq!(proc_name(u32::MAX - 7), None);
        // 이 시험 프로세스는 살아 있지만 Antigravity가 아니다
        assert!(proc_name(std::process::id()).is_some_and(|n| !name_ok(&n)));
        // 접속 정보가 있어도 그 프로세스가 없으면 묻지 않고 「꺼져 있음」으로 안내한다
        let home = std::env::temp_dir().join(format!("deskdusk-agq-pid-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let daemon = home.join(".gemini").join("antigravity").join("daemon");
        std::fs::create_dir_all(&daemon).unwrap();
        std::fs::write(daemon.join("hub_1.json"), format!(r#"{{"httpPort": 51234, "csrfToken": "abc", "pid": {}}}"#, u32::MAX - 7)).unwrap();
        assert_eq!(fetch(&home, 1), Err(NOT_RUNNING.to_string()));
        std::fs::write(daemon.join("hub_1.json"), format!(r#"{{"httpPort": 51234, "csrfToken": "abc", "pid": {}}}"#, std::process::id())).unwrap();
        assert_eq!(fetch(&home, 1), Err(NOT_RUNNING.to_string()));
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn 응답의_묶음과_한도_수에_상한을_둔다() {
        let buckets: Vec<Value> = (0..50).map(|_| json!({"window": "weekly", "remainingFraction": 0.5})).collect();
        let groups: Vec<Value> = (0..50).map(|i| json!({"displayName": format!("G{i}"), "buckets": buckets})).collect();
        let l = parse(&json!({"response": {"groups": groups}}), 1).unwrap();
        assert_eq!(l.more.len(), GROUP_MAX * BUCKET_MAX);
    }

    /// 점검용: 환경 변수가 있을 때만, 이 컴퓨터에서 실행 중인 Antigravity에 실제로 물어 숫자만 출력한다.
    #[test]
    fn 점검용_실제_antigravity_한도_읽기() {
        if std::env::var("DESKDUSK_REAL_USAGE").is_err() {
            return;
        }
        let home = usage::home();
        println!("접속 정보 파일 {}개", hubs_at(&home).len());
        match fetch(&home, 1) {
            Ok(l) => {
                for w in l.primary.iter().chain(l.secondary.iter()).chain(l.more.iter()) {
                    println!("한도 {}분 {:?} 사용 {:.1}% 초기화 {}", w.window_minutes, w.label, w.used_percent, w.resets_at);
                }
            }
            Err(e) => println!("실패: {e}"),
        }
    }

    #[test]
    fn 꺼져_있으면_묻지_않고_실행_중이_아니면_안내만_돌려준다() {
        let home = std::env::temp_dir().join(format!("deskdusk-agq-cur-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        assert_eq!(current(&home, 1_000), None);
        set_on_at(&home, true).unwrap();
        // 접속 정보 파일이 없으니 요청을 보내지 않고 안내만 남긴다
        assert_eq!(hubs_at(&home), vec![]);
        assert_eq!(current(&home, i64::MAX / 8), Some((None, Some(NOT_RUNNING.to_string()))));
        // 접속 정보는 최근 파일부터 정해진 수만 본다
        let daemon = home.join(".gemini").join("antigravity").join("daemon");
        std::fs::create_dir_all(&daemon).unwrap();
        for i in 0..5 {
            std::fs::write(daemon.join(format!("hub_{i}.json")), format!(r#"{{"httpPort": {}, "csrfToken": "t{i}", "pid": 4242}}"#, 50000 + i)).unwrap();
        }
        std::fs::write(daemon.join("other.json"), r#"{"httpPort": 59999, "csrfToken": "x", "pid": 4242}"#).unwrap();
        let hubs = hubs_at(&home);
        assert_eq!(hubs.len(), MAX_HUBS);
        assert!(hubs.iter().all(|h| h.port != 59999));
        let _ = std::fs::remove_dir_all(&home);
    }
}
