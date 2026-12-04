//! 기록 폴더 위치. 기본은 홈 폴더의 ~/.claude 와 ~/.codex 이고,
//! 설정 폴더를 옮겨 쓰는 사람은 직접 고른 위치를 ~/.deskdusk/paths.json 에 기억한다.
//! 고른 값이 없으면 항상 기본 위치를 쓴다.

use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tool {
    Claude,
    Codex,
}

impl Tool {
    pub fn parse(s: &str) -> Option<Tool> {
        match s {
            "claude" => Some(Tool::Claude),
            "codex" => Some(Tool::Codex),
            _ => None,
        }
    }
    fn key(self) -> &'static str {
        match self {
            Tool::Claude => "claude",
            Tool::Codex => "codex",
        }
    }
    /// 설정 폴더의 기본 이름
    fn default_dir(self) -> &'static str {
        match self {
            Tool::Claude => ".claude",
            Tool::Codex => ".codex",
        }
    }
    /// 설정 폴더 안에서 세션 기록이 쌓이는 폴더
    pub fn logs_name(self) -> &'static str {
        match self {
            Tool::Claude => "projects",
            Tool::Codex => "sessions",
        }
    }
}

fn file(home: &Path) -> PathBuf {
    home.join(".deskdusk").join("paths.json")
}

fn load(home: &Path) -> Map<String, Value> {
    std::fs::read_to_string(file(home)).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()).and_then(|v| v.as_object().cloned()).unwrap_or_default()
}

/// 사용자가 직접 고른 설정 폴더(없으면 None).
pub fn chosen_at(home: &Path, tool: Tool) -> Option<PathBuf> {
    load(home).get(tool.key()).and_then(Value::as_str).filter(|s| !s.is_empty()).map(PathBuf::from)
}

/// 설정 폴더: 고른 값이 있으면 그것, 없으면 기본 위치.
pub fn root_at(home: &Path, tool: Tool) -> PathBuf {
    chosen_at(home, tool).unwrap_or_else(|| home.join(tool.default_dir()))
}

/// 세션 기록 폴더.
pub fn logs_at(home: &Path, tool: Tool) -> PathBuf {
    root_at(home, tool).join(tool.logs_name())
}

/// 사용자가 고른 폴더를 설정 폴더로 맞춘다.
/// 설정 폴더(안에 projects·sessions가 있음)를 골라도 되고, 그 기록 폴더 자체를 골라도 된다.
pub fn normalize(tool: Tool, picked: &Path) -> Result<PathBuf, String> {
    if picked.join(tool.logs_name()).is_dir() {
        return Ok(picked.to_path_buf());
    }
    if picked.is_dir() && picked.file_name().and_then(|n| n.to_str()) == Some(tool.logs_name()) {
        if let Some(parent) = picked.parent() {
            return Ok(parent.to_path_buf());
        }
    }
    Err(format!("이 폴더에서 기록을 찾지 못했어요. 안에 「{}」 폴더가 있는 설정 폴더를 골라 주세요.", tool.logs_name()))
}

/// 고른 위치를 기억한다. None이면 기본 위치로 되돌린다.
pub fn set_at(home: &Path, tool: Tool, root: Option<&Path>) -> Result<(), String> {
    let mut m = load(home);
    match root {
        Some(p) => {
            m.insert(tool.key().to_string(), Value::String(p.to_string_lossy().to_string()));
        }
        None => {
            m.remove(tool.key());
        }
    }
    let p = file(home);
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = p.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string(&Value::Object(m)).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &p).map_err(|e| e.to_string())
}

/// 화면에 보일 경로: 홈 폴더는 ~ 로 줄인다.
pub fn display(home: &Path, p: &Path) -> String {
    match p.strip_prefix(home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Ok(rest) => format!("~/{}", rest.to_string_lossy().replace('\\', "/")),
        Err(_) => p.to_string_lossy().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("deskdusk-paths-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn 고른_값이_없으면_기본_위치를_쓴다() {
        let home = temp("default");
        assert_eq!(chosen_at(&home, Tool::Claude), None);
        assert_eq!(logs_at(&home, Tool::Claude), home.join(".claude").join("projects"));
        assert_eq!(logs_at(&home, Tool::Codex), home.join(".codex").join("sessions"));
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn 고른_위치를_기억하고_되돌릴_수_있다() {
        let home = temp("set");
        let alt = home.join("work").join("claude-alt");
        set_at(&home, Tool::Claude, Some(&alt)).unwrap();
        assert_eq!(logs_at(&home, Tool::Claude), alt.join("projects"));
        // 다른 도구는 영향받지 않는다.
        assert_eq!(logs_at(&home, Tool::Codex), home.join(".codex").join("sessions"));
        set_at(&home, Tool::Codex, Some(&home.join("cx"))).unwrap();
        assert_eq!(root_at(&home, Tool::Claude), alt);
        set_at(&home, Tool::Claude, None).unwrap();
        assert_eq!(logs_at(&home, Tool::Claude), home.join(".claude").join("projects"));
        assert_eq!(root_at(&home, Tool::Codex), home.join("cx"));
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn 설정_폴더나_기록_폴더_어느_쪽을_골라도_맞춘다() {
        let home = temp("norm");
        let root = home.join("alt");
        std::fs::create_dir_all(root.join("projects")).unwrap();
        assert_eq!(normalize(Tool::Claude, &root), Ok(root.clone()));
        assert_eq!(normalize(Tool::Claude, &root.join("projects")), Ok(root.clone()));
        // Codex 기록 폴더(sessions)가 없으므로 Codex로는 거절한다.
        assert!(normalize(Tool::Codex, &root).is_err());
        assert!(normalize(Tool::Claude, &home.join("없는폴더")).is_err());
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn 깨진_설정_파일은_기본_위치로_본다() {
        let home = temp("broken");
        std::fs::create_dir_all(home.join(".deskdusk")).unwrap();
        std::fs::write(file(&home), "{깨짐").unwrap();
        assert_eq!(root_at(&home, Tool::Claude), home.join(".claude"));
        std::fs::write(file(&home), r#"{"claude": 3, "codex": ""}"#).unwrap();
        assert_eq!(root_at(&home, Tool::Claude), home.join(".claude"));
        assert_eq!(root_at(&home, Tool::Codex), home.join(".codex"));
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn 홈_폴더는_물결로_줄여_보인다() {
        let home = PathBuf::from("/Users/a");
        assert_eq!(display(&home, &home.join(".claude").join("projects")), "~/.claude/projects");
        assert_eq!(display(&home, Path::new("/Volumes/x/claude")), "/Volumes/x/claude");
    }
}
