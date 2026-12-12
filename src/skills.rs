use std::fs;
use std::path::PathBuf;

use crate::error::{ResmaError, ResmaResult};

const CORE_SKILL: &str = include_str!("../skill-data/core/SKILL.md");

pub fn list_skills() -> serde_json::Value {
    serde_json::json!({
        "ok": true,
        "skills": [
            {
                "name": "core",
                "description": "Agent-first ResmaPDF CLI workflow, JSON receipts, exit codes, and verification"
            }
        ]
    })
}

pub fn get_skill(name: &str) -> ResmaResult<String> {
    match name {
        "core" | "resma" => Ok(CORE_SKILL.to_string()),
        _ => Err(ResmaError::bad_input(format!(
            "unknown skill {name:?}; available: core"
        ))),
    }
}

pub fn install_skills(dir: Option<PathBuf>) -> ResmaResult<serde_json::Value> {
    let target_root = match dir {
        Some(d) => d,
        None => dirs::home_dir()
            .ok_or_else(|| ResmaError::bad_input("could not determine home directory"))?
            .join(".agents")
            .join("skills")
            .join("resma"),
    };
    fs::create_dir_all(&target_root).map_err(|e| {
        ResmaError::bad_input(format!("failed creating {}: {e}", target_root.display()))
    })?;
    let skill_path = target_root.join("SKILL.md");
    fs::write(&skill_path, CORE_SKILL).map_err(|e| {
        ResmaError::bad_input(format!("failed writing {}: {e}", skill_path.display()))
    })?;
    Ok(serde_json::json!({
        "ok": true,
        "installed": skill_path.display().to_string()
    }))
}
