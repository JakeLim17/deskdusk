//! 실험 기능(기본 꺼짐): Google Antigravity 한도 읽기.
//! Antigravity 앱·IDE가 이 컴퓨터 안에 띄우는 언어 서버(language_server)에 남은 한도를 묻는다.
//! - 묻는 곳은 이 컴퓨터(127.0.0.1)뿐이다. 바깥 서버에는 아무것도 보내지 않는다.
//! - 언어 서버의 실행 인자에 든 접속 토큰(--csrf_token)을 읽어 그 서버에만 쓴다. 저장하거나 기록에 남기지 않는다.
//! - 공식으로 문서화된 경로가 아니다. Antigravity가 바뀌면 언제든 안 될 수 있다(그때는 조용히 「값 없음」).
//! - 앱이 꺼져 있으면 언어 서버도 없으므로 마지막으로 받은 값을 「앱 꺼짐」 안내와 함께 보여 준다.
//!
//! 자료 모양은 CodexBar(MIT)의 Antigravity 문서를 참고했다: RetrieveUserQuotaSummary → GetUserStatus 순서로 묻는다.

use crate::usage::{self, LimitWindow};
use serde_json::Value;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock};

/// 이 컴퓨터 안에서만 묻는 것이라 자주 물어도 되지만, 프로세스 목록을 읽는 비용이 있어 1분에 한 번만.
const INTERVAL: i64 = 60;
const SERVICE: &str = "/exa.language_server_pb.LanguageServerService/";
const BODY: &str = r#"{"metadata":{"ideName":"antigravity","extensionName":"antigravity","ideVersion":"unknown","locale":"en"}}"#;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Limits {
    pub observed_at: i64,
    pub plan: Option<String>,
    pub primary: Option<LimitWindow>,
    pub secondary: Option<LimitWindow>,
    pub more: Vec<LimitWindow>,
}

/// 찾은 언어 서버 하나
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Server {
    pub pid: u32,
    pub csrf: String,
    pub ext_port: Option<u16>,
    pub ext_csrf: Option<String>,
}

fn flag_path(home: &Path) -> PathBuf {
    home.join(".deskdusk").join("antigravity.json")
}

pub fn is_on_at(home: &Path) -> bool {
    std::fs::read_to_string(flag_path(home)).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()).is_some_and(|v| v["on"] == true)
}

pub fn is_on() -> bool {
    is_on_at(&usage::home())
}

pub fn set_on(on: bool) -> Result<bool, String> {
    let p = flag_path(&usage::home());
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(p, if on { r#"{"on":true}"# } else { r#"{"on":false}"# }).map_err(|e| e.to_string())?;
    *state().lock().unwrap_or_else(|e| e.into_inner()) = State::default();
    Ok(on)
}

// ───────── 언어 서버 찾기 ─────────

/// 「--이름 값」 또는 「--이름=값」에서 값을 꺼낸다.
fn flag(cmd: &str, name: &str) -> Option<String> {
    let mut it = cmd.split_whitespace();
    while let Some(w) = it.next() {
        if let Some(v) = w.strip_prefix(name) {
            if let Some(v) = v.strip_prefix('=') {
                return Some(v.trim_matches('"').to_string()).filter(|s| !s.is_empty());
            }
            if v.is_empty() {
                return it.next().map(|s| s.trim_matches('"').to_string()).filter(|s| !s.is_empty() && !s.starts_with("--"));
            }
        }
    }
    None
}

/// 프로세스 목록의 한 줄(「pid 명령줄」)이 Antigravity 언어 서버면 읽는다.
/// 앱·IDE의 언어 서버만 본다(접속 토큰이 실행 인자에 있어야 한다). agy CLI는 토큰을 드러내지 않아 다루지 않는다.
pub fn parse_process_line(line: &str) -> Option<Server> {
    let line = line.trim();
    let (pid, cmd) = line.split_once(char::is_whitespace)?;
    let pid: u32 = pid.trim().parse().ok()?;
    let low = cmd.to_ascii_lowercase();
    if !(low.contains("language_server") || low.contains("language-server")) || !low.contains("antigravity") {
        return None;
    }
    let csrf = flag(cmd, "--csrf_token")?;
    Some(Server {
        pid,
        csrf,
        ext_port: flag(cmd, "--extension_server_port").and_then(|p| p.parse().ok()),
        ext_csrf: flag(cmd, "--extension_server_csrf_token"),
    })
}

fn quiet(cmd: &mut Command) -> &mut Command {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd.stdin(Stdio::null()).stderr(Stdio::null())
}

fn run(cmd: &mut Command) -> String {
    quiet(cmd).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default()
}

fn process_lines() -> String {
    #[cfg(target_os = "windows")]
    {
        run(Command::new("powershell").args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Get-CimInstance Win32_Process -Filter \"Name like 'language%'\" | ForEach-Object { \"$($_.ProcessId) $($_.CommandLine)\" }",
        ]))
    }
    #[cfg(not(target_os = "windows"))]
    {
        run(Command::new("ps").args(["-ax", "-o", "pid=,command="]))
    }
}

pub fn find_servers(listing: &str) -> Vec<Server> {
    listing.lines().filter_map(parse_process_line).collect()
}

/// lsof 출력에서 듣고 있는 포트를 꺼낸다(예: 「TCP 127.0.0.1:53417 (LISTEN)」).
pub fn parse_lsof_ports(text: &str) -> Vec<u16> {
    let mut out = Vec::new();
    for l in text.lines().filter(|l| l.contains("(LISTEN)")) {
        let Some(addr) = l.split_whitespace().rev().nth(1) else { continue };
        if let Some(p) = addr.rsplit(':').next().and_then(|p| p.parse().ok()) {
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out
}

/// 윈도우 netstat -ano 출력에서 그 프로세스가 듣고 있는 포트를 꺼낸다.
/// 상태 글자(LISTENING)는 윈도우 언어에 따라 번역될 수 있어, 상대 주소가 「0.0.0.0:0」·「[::]:0」인지로 가린다.
pub fn parse_netstat_ports(text: &str, pid: u32) -> Vec<u16> {
    let mut out = Vec::new();
    for l in text.lines() {
        let w: Vec<&str> = l.split_whitespace().collect();
        if w.len() < 5 || !w[0].eq_ignore_ascii_case("TCP") || !(w[2] == "0.0.0.0:0" || w[2] == "[::]:0") || w.last().and_then(|p| p.parse::<u32>().ok()) != Some(pid) {
            continue;
        }
        if let Some(p) = w[1].rsplit(':').next().and_then(|p| p.parse().ok()) {
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out
}

fn listening_ports(pid: u32) -> Vec<u16> {
    #[cfg(target_os = "windows")]
    {
        let ps = run(Command::new("powershell").args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &format!("Get-NetTCPConnection -State Listen -OwningProcess {pid} | ForEach-Object {{ $_.LocalPort }}"),
        ]));
        let mut ports: Vec<u16> = ps.lines().filter_map(|l| l.trim().parse().ok()).collect();
        ports.dedup();
        if ports.is_empty() {
            ports = parse_netstat_ports(&run(Command::new("netstat").args(["-ano", "-p", "TCP"])), pid);
        }
        ports
    }
    #[cfg(not(target_os = "windows"))]
    {
        parse_lsof_ports(&run(Command::new("lsof").args(["-nP", "-iTCP", "-sTCP:LISTEN", "-a", "-p", &pid.to_string()])))
    }
}

// ───────── 묻기 ─────────

/// 이 컴퓨터의 언어 서버에 묻는다. 토큰이 명령줄에 드러나지 않게 curl 설정을 표준 입력으로 넘긴다.
/// 언어 서버는 자체 서명 인증서를 쓰므로 127.0.0.1에 한해 인증서 확인을 건너뛴다.
fn request(scheme: &str, port: u16, method: &str, token: &str) -> Option<String> {
    if token.contains('"') || token.contains('\n') || token.contains('\\') {
        return None;
    }
    let mut cmd = Command::new("curl");
    cmd.args(["-sS", "-K", "-"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let mut child = cmd.spawn().ok()?;
    let body = BODY.replace('"', "\\\"");
    let config = format!(
        "url = \"{scheme}://127.0.0.1:{port}{SERVICE}{method}\"\ninsecure\nnoproxy = \"*\"\nmax-time = 4\nfail\nrequest = \"POST\"\nheader = \"Content-Type: application/json\"\nheader = \"Connect-Protocol-Version: 1\"\nheader = \"X-Codeium-Csrf-Token: {token}\"\ndata = \"{body}\"\n"
    );
    child.stdin.take()?.write_all(config.as_bytes()).ok()?;
    let out = child.wait_with_output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).to_string())
}

fn fetch_server(s: &Server, now: i64) -> Option<Limits> {
    let ask = |scheme: &str, port: u16, token: &str| -> Option<Limits> {
        let try_one = |method: &str, parse: fn(&Value, i64) -> Option<Limits>| request(scheme, port, method, token).and_then(|b| serde_json::from_str::<Value>(&b).ok()).and_then(|v| parse(&v, now));
        let mut got = try_one("RetrieveUserQuotaSummary", parse_summary).or_else(|| try_one("GetUserStatus", parse_user_status))?;
        if got.plan.is_none() {
            got.plan = request(scheme, port, "GetUserStatus", token).and_then(|b| serde_json::from_str::<Value>(&b).ok()).and_then(|v| plan_of(&v));
        }
        Some(got)
    };
    for port in listening_ports(s.pid) {
        if Some(port) == s.ext_port {
            continue;
        }
        if let Some(l) = ask("https", port, &s.csrf) {
            return Some(l);
        }
    }
    let port = s.ext_port?;
    ask("http", port, s.ext_csrf.as_deref().unwrap_or(&s.csrf))
}

// ───────── 응답 읽기 ─────────

fn to_seconds(v: &Value) -> i64 {
    if let Some(s) = v.as_str() {
        return chrono::DateTime::parse_from_rfc3339(s).map(|d| d.timestamp()).or_else(|_| s.parse::<f64>().map(|n| n as i64)).unwrap_or(0);
    }
    match v.as_f64() {
        Some(n) if n > 1e12 => (n / 1000.0) as i64,
        Some(n) if n > 0.0 => n as i64,
        _ => 0,
    }
}

/// 남은 비율: {"remainingFraction": x} 또는 {"case":"remainingFraction","value": x}
fn remaining(v: &Value) -> Option<f64> {
    v.get("remainingFraction").and_then(Value::as_f64).or_else(|| (v["case"] == "remainingFraction").then(|| v["value"].as_f64()).flatten()).map(|f| f.clamp(0.0, 1.0))
}

fn family(group: &str, bucket: &str) -> String {
    let g = group.to_ascii_lowercase();
    if bucket.starts_with("gemini") || g.contains("gemini") {
        "Gemini".into()
    } else if bucket.starts_with("3p") || g.contains("claude") || g.contains("gpt") {
        "Claude·GPT".into()
    } else {
        group.trim_end_matches(" Models").trim_end_matches(" models").to_string()
    }
}

fn minutes(bucket: &Value) -> i64 {
    let id = bucket["bucketId"].as_str().unwrap_or("").to_ascii_lowercase();
    let name = bucket["displayName"].as_str().unwrap_or("").to_ascii_lowercase();
    let win = bucket["window"].as_str().unwrap_or("").to_ascii_lowercase();
    let all = format!("{id} {name} {win}");
    if all.contains("week") {
        10080
    } else if all.contains("5h") || all.contains("five") || all.contains("5-hour") || all.contains("hour") {
        300
    } else if all.contains("day") {
        1440
    } else {
        0
    }
}

/// 짧은 창 중 가장 많이 찬 것을 primary, 주간 중 가장 많이 찬 것을 secondary로, 나머지는 more로.
fn arrange(mut wins: Vec<LimitWindow>, now: i64, plan: Option<String>) -> Option<Limits> {
    if wins.is_empty() {
        return None;
    }
    let take = |wins: &mut Vec<LimitWindow>, weekly: bool| -> Option<LimitWindow> {
        let i = wins.iter().enumerate().filter(|(_, w)| (w.window_minutes >= 10080) == weekly).max_by(|a, b| a.1.used_percent.total_cmp(&b.1.used_percent)).map(|(i, _)| i)?;
        Some(wins.remove(i))
    };
    let primary = take(&mut wins, false);
    let secondary = take(&mut wins, true);
    Some(Limits { observed_at: now, plan, primary, secondary, more: wins })
}

/// RetrieveUserQuotaSummary 응답: response.groups[].buckets[]
pub fn parse_summary(v: &Value, now: i64) -> Option<Limits> {
    let root = if v.get("response").is_some() { &v["response"] } else { v };
    let mut wins = Vec::new();
    for g in root["groups"].as_array()? {
        let gname = g["displayName"].as_str().unwrap_or("");
        for b in g["buckets"].as_array().into_iter().flatten() {
            let Some(left) = remaining(&b["remaining"]) else { continue };
            let id = b["bucketId"].as_str().unwrap_or("");
            wins.push(LimitWindow { used_percent: ((1.0 - left) * 100.0 * 10.0).round() / 10.0, window_minutes: minutes(b), resets_at: to_seconds(&b["resetTime"]), label: Some(family(gname, id)) });
        }
    }
    arrange(wins, now, None)
}

fn plan_of(v: &Value) -> Option<String> {
    let u = &v["userStatus"];
    [&u["userTier"]["name"], &u["planStatus"]["planInfo"]["planName"], &u["planStatus"]["planInfo"]["displayName"]].into_iter().find_map(|x| x.as_str().filter(|s| !s.is_empty()).map(str::to_string))
}

/// 예전 판 GetUserStatus 응답: 모델별 남은 비율을 Gemini / Claude·GPT 두 묶음으로 모은다(묶음마다 가장 적게 남은 값).
pub fn parse_user_status(v: &Value, now: i64) -> Option<Limits> {
    let cfgs = v["userStatus"]["cascadeModelConfigData"]["clientModelConfigs"].as_array()?;
    let mut by: Vec<(String, f64, i64)> = Vec::new();
    for c in cfgs {
        let q = &c["quotaInfo"];
        let Some(left) = q.get("remainingFraction").and_then(Value::as_f64) else { continue };
        let label = c["label"].as_str().unwrap_or("");
        let fam = if label.to_ascii_lowercase().contains("gemini") { "Gemini" } else { "Claude·GPT" }.to_string();
        let reset = to_seconds(&q["resetTime"]);
        match by.iter_mut().find(|(f, _, _)| *f == fam) {
            Some(e) if left < e.1 => *e = (fam, left, reset),
            Some(_) => {}
            None => by.push((fam, left, reset)),
        }
    }
    let wins = by.into_iter().map(|(f, left, reset)| LimitWindow { used_percent: ((1.0 - left.clamp(0.0, 1.0)) * 1000.0).round() / 10.0, window_minutes: 300, resets_at: reset, label: Some(f) }).collect();
    arrange(wins, now, plan_of(v))
}

// ───────── 상태 ─────────

#[derive(Default)]
struct State {
    next_at: i64,
    last: Option<Limits>,
    running: bool,
    note: Option<String>,
}

fn state() -> &'static Mutex<State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(State::default()))
}

/// 켜져 있으면 (마지막으로 받은 값, 언어 서버를 찾았는지, 안내 문구)를 돌려준다. 1분에 한 번만 실제로 묻는다.
pub fn current(home: &Path, now: i64) -> Option<(Option<Limits>, bool, Option<String>)> {
    if !is_on_at(home) {
        return None;
    }
    let mut s = state().lock().unwrap_or_else(|e| e.into_inner());
    if now >= s.next_at {
        s.next_at = now + INTERVAL;
        let servers = find_servers(&process_lines());
        s.running = !servers.is_empty();
        if servers.is_empty() {
            s.note = Some(if s.last.is_some() { "Antigravity가 꺼져 있어 마지막으로 받은 값이에요." } else { "Antigravity 앱이나 IDE를 열면 한도가 보여요." }.into());
        } else if let Some(l) = servers.iter().find_map(|sv| fetch_server(sv, now)) {
            s.last = Some(l);
            s.note = None;
        } else {
            s.note = Some("Antigravity는 찾았지만 한도를 읽지 못했어요. Antigravity가 바뀌었을 수 있어요(실험 기능).".into());
        }
    }
    Some((s.last.clone(), s.running || s.last.is_some(), s.note.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn 언어_서버_줄에서_토큰과_포트를_읽는다() {
        let l = "  4242 /Applications/Antigravity.app/Contents/Resources/app/extensions/antigravity/bin/language_server_macos_arm --csrf_token abc-123 --extension_server_port 53110 --extension_server_csrf_token=ext-9 --app_data_dir antigravity";
        assert_eq!(parse_process_line(l), Some(Server { pid: 4242, csrf: "abc-123".into(), ext_port: Some(53110), ext_csrf: Some("ext-9".into()) }));
        // 윈도우 경로
        let w = r"9100 C:\Users\me\AppData\Local\Programs\Antigravity\resources\app\extensions\antigravity\bin\language_server_windows_x64.exe --csrf_token t0k --app_data_dir antigravity";
        assert_eq!(parse_process_line(w).map(|s| (s.pid, s.csrf)), Some((9100, "t0k".into())));
    }

    #[test]
    fn 다른_언어_서버나_토큰_없는_것은_고르지_않는다() {
        assert_eq!(parse_process_line("12 /usr/bin/language_server --csrf_token x"), None);
        assert_eq!(parse_process_line("12 /Applications/Antigravity.app/language_server_macos --app_data_dir antigravity"), None);
        assert_eq!(parse_process_line("12 /Applications/Antigravity.app/Contents/MacOS/Electron"), None);
        assert_eq!(parse_process_line("12 antigravity/language_server --csrf_token --port 3"), None);
    }

    #[test]
    fn 듣고_있는_포트를_읽는다() {
        let lsof = "COMMAND   PID USER   FD   TYPE DEVICE SIZE/OFF NODE NAME\nlanguage_ 4242 me   12u  IPv4 0x1      0t0  TCP 127.0.0.1:53417 (LISTEN)\nlanguage_ 4242 me   13u  IPv4 0x2      0t0  TCP 127.0.0.1:53418 (LISTEN)\n";
        assert_eq!(parse_lsof_ports(lsof), vec![53417, 53418]);
        let ns = "  TCP    127.0.0.1:53417        0.0.0.0:0              LISTENING       9100\n  TCP    127.0.0.1:53419        0.0.0.0:0              수신 대기       9100\n  TCP    127.0.0.1:443          0.0.0.0:0              LISTENING       4\n  TCP    127.0.0.1:53418        127.0.0.1:5000         ESTABLISHED     9100\n";
        assert_eq!(parse_netstat_ports(ns, 9100), vec![53417, 53419]);
    }

    #[test]
    fn 한도_요약을_세션_주간으로_나눈다() {
        let v = json!({"response":{"groups":[
            {"displayName":"Gemini Models","buckets":[
                {"bucketId":"gemini-weekly","displayName":"Weekly Limit","remaining":{"remainingFraction":0.82},"resetTime":"2026-06-19T08:45:39Z"},
                {"bucketId":"gemini-5h","displayName":"Five Hour Limit","remaining":{"remainingFraction":0.91},"resetTime":"2026-06-15T11:39:34Z"}]},
            {"displayName":"Claude and GPT models","buckets":[
                {"bucketId":"3p-weekly","displayName":"Weekly Limit","remaining":{"remainingFraction":0.64},"resetTime":"2026-06-20T00:39:54Z"},
                {"bucketId":"3p-5h","displayName":"Five Hour Limit","remaining":{"case":"remainingFraction","value":0.73}}]}]}});
        let l = parse_summary(&v, 100).unwrap();
        let p = l.primary.unwrap();
        assert_eq!((p.window_minutes, p.used_percent, p.label.as_deref(), p.resets_at), (300, 27.0, Some("Claude·GPT"), 0));
        let s = l.secondary.unwrap();
        assert_eq!((s.window_minutes, s.used_percent, s.label.as_deref()), (10080, 36.0, Some("Claude·GPT")));
        assert_eq!(l.more.len(), 2);
        assert!(l.more.iter().any(|w| w.label.as_deref() == Some("Gemini") && w.window_minutes == 10080 && w.resets_at == 1781858739));
    }

    #[test]
    fn 남은_비율이_없는_칸은_건너뛰고_하나도_없으면_값_없음() {
        let v = json!({"response":{"groups":[{"displayName":"Gemini Models","buckets":[{"bucketId":"gemini-weekly","displayName":"Weekly Limit"}]}]}});
        assert_eq!(parse_summary(&v, 1), None);
        assert_eq!(parse_summary(&json!({"code":"unauthenticated"}), 1), None);
    }

    #[test]
    fn 예전_판_응답은_두_묶음으로_모은다() {
        let v = json!({"userStatus":{"userTier":{"name":"Google AI Pro"},"cascadeModelConfigData":{"clientModelConfigs":[
            {"label":"Gemini 3 Pro (High)","quotaInfo":{"remainingFraction":0.6,"resetTime":"2026-06-15T11:39:34Z"}},
            {"label":"Gemini 3 Flash","quotaInfo":{"remainingFraction":0.9}},
            {"label":"Claude Sonnet 4.5","quotaInfo":{"remainingFraction":0.25,"resetTime":"1781523574"}},
            {"label":"Lite","quotaInfo":{}}]}}});
        let l = parse_user_status(&v, 1).unwrap();
        assert_eq!(l.plan.as_deref(), Some("Google AI Pro"));
        let p = l.primary.unwrap();
        assert_eq!((p.label.as_deref(), p.used_percent, p.resets_at), (Some("Claude·GPT"), 75.0, 1781523574));
        assert_eq!(l.more[0].label.as_deref(), Some("Gemini"));
        assert_eq!(l.more[0].used_percent, 40.0);
    }

    #[test]
    fn 꺼져_있으면_아무것도_하지_않는다() {
        let d = std::env::temp_dir().join(format!("deskdusk-ag-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        assert!(current(&d, 1).is_none());
        std::fs::create_dir_all(d.join(".deskdusk")).unwrap();
        std::fs::write(d.join(".deskdusk/antigravity.json"), r#"{"on":true}"#).unwrap();
        assert!(is_on_at(&d));
        let _ = std::fs::remove_dir_all(&d);
    }
}
