//! Antigravity(구글)의 로컬 기록에서 토큰 사용량을 읽는다. 읽기 전용이고 네트워크 호출은 없다.
//! - 대화마다 ~/.gemini/antigravity/conversations/<id>.db (SQLite) 가 하나씩 있다.
//! - `steps.metadata`(protobuf): #1 = 만든 시각{#1 초}, #9 = 사용량{#2 새 입력, #3 출력, #4 캐시 쓰기, #5 캐시 읽기, #11 응답 id}
//! - `gen_metadata.data`(protobuf): #1{#4 = 같은 사용량, #19 = 모델 id}
//! - 프로젝트는 conversation_summaries.db 의 `workspace_uris`.
//!
//! 한도(남은 비율·초기화 시각)는 파일에 남지 않아 읽지 않는다.
//! 필드 번호는 2.39.0에서 확인한 값이고 공개 규격이 아니어서, 모양이 다르면 그 줄은 조용히 건너뛴다.
//! (#4·#5 캐시 값과 antigravity-ide·antigravity-cli 폴더는 실제 기록으로 확인하지 못했다.)

use crate::usage::Tokens;
use rusqlite::{Connection, OpenFlags};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

/// 판(앱·IDE·CLI)마다 다른 자료 폴더 이름.
const APPS: [&str; 3] = ["antigravity", "antigravity-ide", "antigravity-cli"];
/// 최근 3분 안에 바뀐 대화를 「작업 중」으로 본다(usage와 같은 기준).
const ACTIVE_SECONDS: u64 = 180;

/// 모델이 한 번 답한 기록.
#[derive(Clone, Debug, PartialEq)]
pub struct Gen {
    pub ts: i64,
    pub input: u64,
    pub output: u64,
    pub cache_write: u64,
    pub cache_read: u64,
    pub model: String,
    /// 같은 응답을 두 번 세지 않기 위한 응답 id
    pub response_id: Option<String>,
    /// 작업 폴더 경로(없으면 빈 글자)
    pub workspace: String,
}

impl Gen {
    pub fn tokens(&self) -> Tokens {
        Tokens { input: self.input, cache_read: self.cache_read, cache_write: self.cache_write, cache_write_1h: 0, output: self.output }
    }
}

#[derive(Default, Debug)]
pub struct Collected {
    /// 자료 폴더가 있는지
    pub found: bool,
    /// 작업 중인 대화 수
    pub active: u32,
    pub gens: Vec<Gen>,
}

// ── protobuf: 필요한 만큼만 읽는다 ───────────────────────────────

enum Val<'a> {
    Int(u64),
    Bytes(&'a [u8]),
}

fn varint(b: &[u8], i: &mut usize) -> Option<u64> {
    let mut v = 0u64;
    for shift in (0..64).step_by(7) {
        let c = *b.get(*i)?;
        *i += 1;
        v |= u64::from(c & 0x7f) << shift;
        if c < 0x80 {
            return Some(v);
        }
    }
    None
}

/// 메시지 한 층의 필드를 편다. 모양이 깨졌으면 None.
fn fields(b: &[u8]) -> Option<Vec<(u64, Val<'_>)>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let key = varint(b, &mut i)?;
        let (field, wire) = (key >> 3, key & 7);
        match wire {
            0 => out.push((field, Val::Int(varint(b, &mut i)?))),
            1 => i = i.checked_add(8).filter(|e| *e <= b.len())?,
            5 => i = i.checked_add(4).filter(|e| *e <= b.len())?,
            2 => {
                let n = usize::try_from(varint(b, &mut i)?).ok()?;
                let end = i.checked_add(n).filter(|e| *e <= b.len())?;
                out.push((field, Val::Bytes(&b[i..end])));
                i = end;
            }
            _ => return None,
        }
    }
    Some(out)
}

fn int(fs: &[(u64, Val<'_>)], n: u64) -> u64 {
    fs.iter().find_map(|(f, v)| match v {
        Val::Int(x) if *f == n => Some(*x),
        _ => None,
    }).unwrap_or(0)
}

fn bytes<'a>(fs: &'a [(u64, Val<'a>)], n: u64) -> Option<&'a [u8]> {
    fs.iter().find_map(|(f, v)| match v {
        Val::Bytes(x) if *f == n => Some(*x),
        _ => None,
    })
}

fn text(fs: &[(u64, Val<'_>)], n: u64) -> Option<String> {
    bytes(fs, n).and_then(|b| std::str::from_utf8(b).ok()).filter(|s| !s.is_empty()).map(str::to_string)
}

/// 사용량 묶음: (새 입력, 출력, 캐시 쓰기, 캐시 읽기, 응답 id)
fn usage_of(b: &[u8]) -> Option<(u64, u64, u64, u64, Option<String>)> {
    let fs = fields(b)?;
    Some((int(&fs, 2), int(&fs, 3), int(&fs, 4), int(&fs, 5), text(&fs, 11)))
}

/// steps.metadata 한 줄 → (시각, 사용량). 사용량이 없는 단계(사용자 입력 등)는 None.
fn step_of(metadata: &[u8]) -> Option<(i64, (u64, u64, u64, u64, Option<String>))> {
    let fs = fields(metadata)?;
    let usage = usage_of(bytes(&fs, 9)?)?;
    if usage.0 + usage.1 == 0 {
        return None;
    }
    let ts = i64::try_from(int(&fields(bytes(&fs, 1)?)?, 1)).ok()?;
    // 2020년 이전·먼 미래 값은 시각이 아닌 것으로 본다(규격이 바뀌었을 때 엉뚱한 날에 쌓이지 않게).
    if !(1_577_836_800..=4_102_444_800).contains(&ts) {
        return None;
    }
    Some((ts, usage))
}

/// gen_metadata.data 한 줄 → (응답 id, 모델 id)
fn gen_of(data: &[u8]) -> Option<(Option<String>, String)> {
    let top = fields(data)?;
    let chat = fields(bytes(&top, 1)?)?;
    let model = text(&chat, 19)?;
    let id = bytes(&chat, 4).and_then(usage_of).and_then(|u| u.4);
    Some((id, model))
}

// ── SQLite ──────────────────────────────────────────────────────

fn open(path: &Path) -> Option<Connection> {
    let ro = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let mut wal = path.as_os_str().to_owned();
    wal.push("-wal");
    // WAL 파일이 있을 때(Antigravity가 쓰는 중)만 보통 방식으로 연다. 최근에 쓴 줄까지 읽기 위해서다.
    if Path::new(&wal).exists() {
        if let Ok(c) = Connection::open_with_flags(path, ro) {
            if c.query_row("select count(*) from sqlite_master", [], |r| r.get::<_, i64>(0)).is_ok() {
                return Some(c);
            }
        }
    }
    // 그 밖에는 본 파일만 읽는다. 이렇게 열면 남의 폴더에 보조 파일(-shm, -wal)을 만들지 않는다.
    let uri = format!("file:{}?immutable=1", path.to_str()?.replace('%', "%25").replace('?', "%3f").replace('#', "%23"));
    Connection::open_with_flags(uri, ro | OpenFlags::SQLITE_OPEN_URI).ok()
}

/// 대화 파일 하나를 읽는다. 표가 없거나 모양이 다르면 빈 목록.
fn read_conversation(path: &Path) -> Vec<Gen> {
    let Some(db) = open(path) else { return Vec::new() };
    let mut models: HashMap<String, String> = HashMap::new();
    let mut last_model = String::new();
    if let Ok(mut st) = db.prepare("select data from gen_metadata order by idx") {
        let rows = st.query_map([], |r| r.get::<_, Option<Vec<u8>>>(0));
        for data in rows.into_iter().flatten().flatten().flatten() {
            if let Some((id, model)) = gen_of(&data) {
                if let Some(id) = id {
                    models.insert(id, model.clone());
                }
                last_model = model;
            }
        }
    }
    let mut out = Vec::new();
    let Ok(mut st) = db.prepare("select metadata from steps order by idx") else { return out };
    let rows = st.query_map([], |r| r.get::<_, Option<Vec<u8>>>(0));
    for md in rows.into_iter().flatten().flatten().flatten() {
        let Some((ts, (input, output, cache_write, cache_read, response_id))) = step_of(&md) else { continue };
        let model = response_id.as_ref().and_then(|id| models.get(id)).cloned().unwrap_or_else(|| last_model.clone());
        out.push(Gen { ts, input, output, cache_write, cache_read, model, response_id, workspace: String::new() });
    }
    out
}

/// `workspace_uris` 값에서 첫 작업 폴더 경로를 꺼낸다(file:// 주소가 하나 이상 들어 있다고 보고 느슨하게 읽는다).
fn first_workspace(uris: &str) -> String {
    let Some(at) = uris.find("file://") else { return String::new() };
    let rest = &uris[at + 7..];
    let end = rest.find(|c: char| matches!(c, '"' | ',' | ']' | '\n' | ' ')).unwrap_or(rest.len());
    percent_decode(&rest[..end])
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = (b[i] == b'%').then(|| s.get(i + 1..i + 3)).flatten().and_then(|h| u8::from_str_radix(h, 16).ok());
        match hex {
            Some(v) => {
                out.push(v);
                i += 3;
            }
            None => {
                out.push(b[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// 대화 id → 작업 폴더
fn read_workspaces(path: &Path) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let Some(db) = open(path) else { return out };
    let Ok(mut st) = db.prepare("select conversation_id, workspace_uris from conversation_summaries") else { return out };
    let rows = st.query_map([], |r| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, Option<String>>(1)?)));
    for (id, uris) in rows.into_iter().flatten().flatten() {
        if let (Some(id), Some(uris)) = (id, uris) {
            let ws = first_workspace(&uris);
            if !ws.is_empty() {
                out.insert(id, ws);
            }
        }
    }
    out
}

// ── 모으기 ──────────────────────────────────────────────────────

/// 파일이 바뀌었는지 보는 값: 본 파일과 WAL 파일의 (바뀐 시각, 크기)
type Stamp = [(Option<SystemTime>, u64); 2];

fn stamp(path: &Path) -> Stamp {
    let one = |p: &Path| std::fs::metadata(p).map(|m| (m.modified().ok(), m.len())).unwrap_or((None, 0));
    let mut wal = path.as_os_str().to_owned();
    wal.push("-wal");
    [one(path), one(Path::new(&wal))]
}

struct Cached {
    stamp: Stamp,
    gens: Vec<Gen>,
}

fn cache() -> &'static Mutex<HashMap<PathBuf, Cached>> {
    static CACHE: OnceLock<Mutex<HashMap<PathBuf, Cached>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 이 홈 폴더에서 Antigravity 자료 폴더로 볼 위치들.
pub fn roots_at(home: &Path) -> Vec<PathBuf> {
    APPS.iter().map(|a| home.join(".gemini").join(a)).collect()
}

/// 화면에 보여 줄 대표 위치(있는 것 가운데 첫째, 없으면 기본 위치).
pub fn main_dir_at(home: &Path) -> PathBuf {
    let roots = roots_at(home);
    roots.iter().find(|r| r.join("conversations").is_dir()).unwrap_or(&roots[0]).join("conversations")
}

pub fn found_at(home: &Path) -> bool {
    roots_at(home).iter().any(|r| r.join("conversations").is_dir())
}

/// `since` 이후의 기록을 모은다. 바뀌지 않은 대화 파일은 다시 열지 않는다.
pub fn collect_at(home: &Path, since: i64) -> Collected {
    let mut out = Collected::default();
    let mut cache = cache().lock().unwrap_or_else(|e| e.into_inner());
    let recent = SystemTime::now() - std::time::Duration::from_secs(ACTIVE_SECONDS);
    let since_sys = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(since.max(0) as u64);
    let mut alive: Vec<PathBuf> = Vec::new();
    for root in roots_at(home) {
        let dir = root.join("conversations");
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        out.found = true;
        let workspaces = read_workspaces(&root.join("conversation_summaries.db"));
        for e in rd.flatten() {
            let path = e.path();
            if path.extension().is_none_or(|x| x != "db") {
                continue;
            }
            let st = stamp(&path);
            let newest = st.iter().filter_map(|s| s.0).max();
            if newest.is_some_and(|m| m >= recent) {
                out.active += 1;
            }
            // 보여 주는 기간 안에 바뀐 적이 없는 대화는 열지 않는다.
            if newest.is_none_or(|m| m < since_sys) {
                continue;
            }
            let fresh = cache.get(&path).is_some_and(|c| c.stamp == st);
            if !fresh {
                let gens = read_conversation(&path);
                cache.insert(path.clone(), Cached { stamp: st, gens });
            }
            let id = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            let ws = workspaces.get(id).cloned().unwrap_or_default();
            if let Some(c) = cache.get(&path) {
                out.gens.extend(c.gens.iter().filter(|g| g.ts >= since).cloned().map(|mut g| {
                    g.workspace = ws.clone();
                    g
                }));
            }
            alive.push(path);
        }
    }
    // 지워졌거나 기간 밖으로 나간 대화는 기억에서도 지운다(이 홈 폴더의 것만).
    let gemini = home.join(".gemini");
    cache.retain(|p, _| !p.starts_with(&gemini) || alive.contains(p));
    out
}

/// 시험용 기록 만들기(다른 모듈의 시험에서도 쓴다).
#[cfg(test)]
pub(crate) mod fixture {
    use rusqlite::Connection;
    use std::path::Path;

    pub(crate) fn put_varint(out: &mut Vec<u8>, mut v: u64) {
        while v >= 0x80 {
            out.push((v as u8 & 0x7f) | 0x80);
            v >>= 7;
        }
        out.push(v as u8);
    }
    pub(crate) fn pb_int(field: u64, v: u64) -> Vec<u8> {
        let mut o = Vec::new();
        put_varint(&mut o, field << 3);
        put_varint(&mut o, v);
        o
    }
    pub(crate) fn pb_bytes(field: u64, b: &[u8]) -> Vec<u8> {
        let mut o = Vec::new();
        put_varint(&mut o, (field << 3) | 2);
        put_varint(&mut o, b.len() as u64);
        o.extend_from_slice(b);
        o
    }
    pub(crate) fn usage_pb(input: u64, output: u64, cache_write: u64, cache_read: u64, id: &str) -> Vec<u8> {
        [pb_int(1, 1525), pb_int(2, input), pb_int(3, output), pb_int(4, cache_write), pb_int(5, cache_read), pb_int(9, 25), pb_bytes(11, id.as_bytes())].concat()
    }
    pub(crate) fn step_pb(ts: u64, usage: Option<&[u8]>) -> Vec<u8> {
        let mut o = pb_bytes(1, &[pb_int(1, ts), pb_int(2, 746_643_000)].concat());
        o.extend(pb_int(3, 2));
        if let Some(u) = usage {
            o.extend(pb_bytes(9, u));
        }
        o.extend(pb_bytes(12, b"9f8e7d6c-0000-0000-0000-000000000000"));
        o
    }
    pub(crate) fn gen_pb(usage: &[u8], model: &str) -> Vec<u8> {
        let chat = [pb_bytes(4, usage), pb_bytes(19, model.as_bytes()), pb_bytes(21, b"Display Name")].concat();
        [pb_bytes(2, b"x"), pb_bytes(3, &pb_int(1, 1525)), pb_bytes(1, &chat)].concat()
    }

    pub(crate) fn make_conversation(path: &Path, steps: &[Vec<u8>], gens: &[Vec<u8>]) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let db = Connection::open(path).unwrap();
        db.execute_batch("create table steps (idx integer, step_type integer not null default 0, metadata blob); create table gen_metadata (idx integer, data blob, size integer not null default 0, primary key (idx));").unwrap();
        for (i, s) in steps.iter().enumerate() {
            db.execute("insert into steps (idx, metadata) values (?1, ?2)", rusqlite::params![i as i64, s]).unwrap();
        }
        for (i, g) in gens.iter().enumerate() {
            db.execute("insert into gen_metadata (idx, data) values (?1, ?2)", rusqlite::params![i as i64, g]).unwrap();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fixture::*;
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static SEQ: AtomicU32 = AtomicU32::new(0);

    fn tmp() -> PathBuf {
        let d = std::env::temp_dir().join(format!("deskdusk-agy-{}-{}", std::process::id(), SEQ.fetch_add(1, Ordering::SeqCst)));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    const NOW: u64 = 1_796_970_413;

    #[test]
    fn 단계_기록에서_시각과_토큰을_읽는다() {
        let u = usage_pb(17_059, 34, 0, 0, "resp-1");
        let (ts, (input, output, cw, cr, id)) = step_of(&step_pb(NOW, Some(&u))).unwrap();
        assert_eq!((ts, input, output, cw, cr), (NOW as i64, 17_059, 34, 0, 0));
        assert_eq!(id.as_deref(), Some("resp-1"));
        // 사용량이 없는 단계(사용자 입력)는 세지 않는다.
        assert!(step_of(&step_pb(NOW, None)).is_none());
        // 토큰이 0이면 세지 않는다.
        assert!(step_of(&step_pb(NOW, Some(&usage_pb(0, 0, 0, 0, "z")))).is_none());
    }

    #[test]
    fn 깨진_값과_엉뚱한_시각은_건너뛴다() {
        assert!(step_of(&[0xff, 0xff, 0xff]).is_none());
        assert!(step_of(b"").is_none());
        // 길이가 실제보다 길게 적힌 값
        assert!(step_of(&[0x0a, 0x7f, 0x01]).is_none());
        // 시각이 초 단위가 아닌 값(밀리초)이면 버린다.
        let u = usage_pb(10, 10, 0, 0, "r");
        assert!(step_of(&step_pb(NOW * 1000, Some(&u))).is_none());
        assert!(step_of(&step_pb(12, Some(&u))).is_none());
        assert!(gen_of(&[0x08]).is_none());
    }

    #[test]
    fn 대화_파일에서_모델을_응답_id로_맞춘다() {
        let d = tmp();
        let p = d.join("c.db");
        let (u1, u2, u3) = (usage_pb(1000, 50, 20, 300, "a"), usage_pb(2000, 70, 0, 900, "b"), usage_pb(5, 5, 0, 0, "모름"));
        make_conversation(
            &p,
            &[step_pb(NOW, None), step_pb(NOW + 3, Some(&u1)), step_pb(NOW + 9, Some(&u2)), step_pb(NOW + 12, Some(&u3))],
            &[gen_pb(&u1, "gemini-4-hydrogen"), gen_pb(&u2, "claude-opus-5-5")],
        );
        let g = read_conversation(&p);
        assert_eq!(g.len(), 3);
        assert_eq!((g[0].ts, g[0].input, g[0].output, g[0].cache_write, g[0].cache_read), (NOW as i64 + 3, 1000, 50, 20, 300));
        assert_eq!(g[0].model, "gemini-4-hydrogen");
        assert_eq!(g[1].model, "claude-opus-5-5");
        // 맞는 응답 id가 없으면 그 대화에서 마지막으로 쓴 모델로 본다.
        assert_eq!(g[2].model, "claude-opus-5-5");
        assert_eq!(g[0].tokens().total(), 1370);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn 표가_없거나_데이터베이스가_아니면_빈_목록이다() {
        let d = tmp();
        std::fs::write(d.join("x.db"), b"not a database at all").unwrap();
        assert!(read_conversation(&d.join("x.db")).is_empty());
        Connection::open(d.join("empty.db")).unwrap().execute_batch("create table other (a)").unwrap();
        assert!(read_conversation(&d.join("empty.db")).is_empty());
        assert!(read_conversation(&d.join("없는 파일.db")).is_empty());
        assert!(read_workspaces(&d.join("x.db")).is_empty());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn 읽어도_폴더에_파일을_만들지_않는다() {
        let d = tmp();
        let p = d.join("c.db");
        let u = usage_pb(10, 5, 0, 0, "a");
        make_conversation(&p, &[step_pb(NOW, Some(&u))], &[gen_pb(&u, "m")]);
        // Antigravity처럼 WAL 방식으로 바꾼 뒤 닫는다(닫으면 보조 파일이 사라진다).
        Connection::open(&p).unwrap().execute_batch("pragma journal_mode=wal; create table t (a); drop table t;").unwrap();
        let before: Vec<_> = std::fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name()).collect();
        assert_eq!(read_conversation(&p).len(), 1);
        let after: Vec<_> = std::fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name()).collect();
        assert_eq!(before, after);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn 작업_폴더_주소를_경로로_바꾼다() {
        assert_eq!(first_workspace("file:///Users/demo/my%20app"), "/Users/demo/my app");
        assert_eq!(first_workspace("[\"file:///w/a\",\"file:///w/b\"]"), "/w/a");
        assert_eq!(first_workspace("file:///c%3A/Users/demo/proj\nfile:///x"), "/c:/Users/demo/proj");
        assert_eq!(first_workspace(""), "");
        assert_eq!(first_workspace("outside-of-project"), "");
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_decode("%ED%95%9C"), "한");
    }

    #[test]
    fn 홈_폴더에서_기간_안의_기록만_모으고_작업_폴더를_붙인다() {
        let home = tmp();
        assert!(!found_at(&home));
        assert!(!collect_at(&home, 0).found);
        let root = home.join(".gemini").join("antigravity");
        let id = "0a1b2c3d-0000-0000-0000-000000000001";
        let (u1, u2) = (usage_pb(100, 10, 0, 0, "old"), usage_pb(200, 20, 0, 0, "new"));
        make_conversation(&root.join("conversations").join(format!("{id}.db")), &[step_pb(NOW - 900_000, Some(&u1)), step_pb(NOW, Some(&u2))], &[gen_pb(&u2, "gemini-4-hydrogen")]);
        // CLI 판 폴더에도 대화가 하나 있다.
        make_conversation(&home.join(".gemini").join("antigravity-cli").join("conversations").join("other.db"), &[step_pb(NOW + 5, Some(&usage_pb(7, 3, 0, 0, "cli")))], &[]);
        // 대화가 아닌 파일은 무시한다.
        std::fs::write(root.join("conversations").join("memo.txt"), b"x").unwrap();
        let s = Connection::open(root.join("conversation_summaries.db")).unwrap();
        s.execute_batch("create table conversation_summaries (conversation_id text, workspace_uris text not null)").unwrap();
        s.execute("insert into conversation_summaries values (?1, ?2)", rusqlite::params![id, "file:///Users/demo/sketchPad"]).unwrap();
        drop(s);

        assert!(found_at(&home));
        assert_eq!(main_dir_at(&home), root.join("conversations"));
        let c = collect_at(&home, NOW as i64 - 100);
        assert!(c.found);
        assert_eq!(c.active, 2);
        let mut got: Vec<(u64, String, String)> = c.gens.iter().map(|g| (g.input, g.workspace.clone(), g.model.clone())).collect();
        got.sort();
        assert_eq!(got, vec![(7, String::new(), String::new()), (200, "/Users/demo/sketchPad".to_string(), "gemini-4-hydrogen".to_string())]);
        // 다시 불러도 같은 값이다(바뀌지 않은 파일은 기억한 값을 쓴다).
        assert_eq!(collect_at(&home, NOW as i64 - 100).gens.len(), 2);
        // 기간을 넓히면 옛 기록도 나온다.
        assert_eq!(collect_at(&home, 0).gens.len(), 3);
        let _ = std::fs::remove_dir_all(home);
    }
}
