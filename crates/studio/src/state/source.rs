//! Editable workspace and registered readonly source access.
use super::*;

impl StudioState {
    pub fn read(&self, path: &str) -> Result<Value> {
        if path.starts_with("application:") || path.starts_with("injectra:") {
            let model = lock(&self.model)?;
            let f = model.readonly.get(path).ok_or_else(|| {
                ApiError::new(
                    404,
                    "not_found",
                    "Source is not registered for this artifact",
                    "NotExecuted",
                )
            })?;
            let content = f.content.as_ref().ok_or_else(|| {
                ApiError::unsupported("This source is metadata-only or is not readable text")
            })?;
            let mut result = serde_json::to_value(f)?;
            result["content"] = json!(content);
            return Ok(result);
        }
        let relative = path.strip_prefix("user:").unwrap_or(path);
        let sources = lock(&self.sources)?;
        let w = sources
            .workspace
            .as_ref()
            .ok_or_else(|| ApiError::conflict("Workspace not initialized"))?;
        let file = w
            .files()?
            .into_iter()
            .find(|f| f.path == relative)
            .ok_or_else(|| {
                ApiError::new(
                    404,
                    "not_found",
                    "Workspace source not found",
                    "NotExecuted",
                )
            })?;
        let content = w.read(relative)?;
        let mut result = serde_json::to_value(file)?;
        result["path"] = json!(format!("user:{relative}"));
        result["relative_path"] = json!(relative);
        result["hash"] = json!(injectra_workspace::content_hash(content.as_bytes()));
        result["content"] = json!(content);
        Ok(result)
    }
    pub fn save(&self, path: &str, content: &str, expected: Option<&str>) -> Result<Value> {
        if path.starts_with("application:") || path.starts_with("injectra:") {
            return Err(ApiError::new(
                403,
                "readonly",
                "Only user increments can be edited",
                "NotExecuted",
            ));
        }
        let relative = path.strip_prefix("user:").unwrap_or(path);
        let saved = {
            let sources = lock(&self.sources)?;
            let w = sources
                .workspace
                .as_ref()
                .ok_or_else(|| ApiError::conflict("Workspace not initialized"))?;
            match w.save_if_match(relative, content, expected)? {
                SaveOutcome::Saved { file } => file,
                SaveOutcome::Conflict { current_hash } => {
                    return Err(ApiError::conflict(format!(
                        "Source changed externally; current hash: {}",
                        current_hash.as_deref().unwrap_or("absent")
                    )));
                }
            }
        };
        self.refresh_sources().map_err(|e| {
            ApiError::new(
                500,
                "snapshot",
                format!("File saved, but revision capture failed: {e}"),
                "Executed",
            )
        })?;
        self.publish();
        Ok(json!({"revision":lock(&self.model)?.revision,"file":saved}))
    }
    pub fn import(&self, manifest: &Path) -> Result<Value> {
        {
            let mut sources = lock(&self.sources)?;
            if sources.workspace.is_some() || fs::read_dir(&sources.root)?.next().is_some() {
                return Err(ApiError::conflict("Import requires a new empty workspace"));
            }
            sources.workspace = Some(Workspace::import_manifest(&sources.root, manifest)?);
        }
        self.refresh_sources().map_err(|e| {
            ApiError::new(
                500,
                "snapshot",
                format!("Import copied files, but revision capture failed: {e}"),
                "Executed",
            )
        })?;
        self.publish();
        self.state()
    }
}
