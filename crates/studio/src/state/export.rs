//! Portable selectors for explicitly selected export documents.
use super::*;

impl StudioState {
    pub fn resolve_export(&self, mut request: ExportRequest) -> Result<ExportRequest> {
        let m = lock(&self.model)?;
        let target = request
            .target
            .as_ref()
            .map(|id| {
                m.targets
                    .iter()
                    .find(|t| &t.id == id)
                    .ok_or_else(ApiError::stale)
            })
            .transpose()?;
        if target.is_some_and(|t| {
            request
                .generation
                .as_ref()
                .is_some_and(|g| g != &t.generation)
        }) {
            return Err(ApiError::stale());
        }
        if request.origin.as_ref().is_some_and(|v| !v.is_empty())
            || request.path_suffix.as_ref().is_some_and(|v| !v.is_empty())
        {
            return Ok(request);
        }
        let target = target.ok_or_else(|| {
            ApiError::invalid("Export requires a selected target or an explicit page selector")
        })?;
        let url = url::Url::parse(&target.url)
            .map_err(|_| ApiError::invalid("Target URL cannot define an export selector"))?;
        request.origin = Some(
            format!("{}://{}", url.scheme(), url.host_str().unwrap_or(""))
                + &url.port().map(|p| format!(":{p}")).unwrap_or_default(),
        );
        request.path_suffix = Some(if url.scheme() == "file" {
            let app = m.artifact.as_ref().and_then(|a| a.get("app")).and_then(Value::as_str).ok_or_else(|| ApiError::unsupported("A file target requires the current prepared artifact to derive a portable selector"))?;
            let app_url = url::Url::from_file_path(app)
                .map_err(|_| ApiError::invalid("Prepared artifact path is not absolute"))?;
            if url
                .host_str()
                .is_some_and(|h| !h.is_empty() && h != "localhost")
            {
                return Err(ApiError::unsupported(
                    "Remote file target requires an explicit page selector",
                ));
            }
            let suffix = url.path().strip_prefix(app_url.path()).filter(|p| p.starts_with('/')).ok_or_else(|| ApiError::unsupported("Target is outside the prepared artifact; provide an explicit portable page selector"))?;
            suffix.to_string()
        } else if url.host_str().is_some() {
            url.path().to_string()
        } else {
            return Err(ApiError::unsupported(
                "Opaque target URL requires an explicit page selector",
            ));
        });
        Ok(request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn export_selector_tracks_current_document_and_survives_artifact_move() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("workspace");
        Workspace::create(&root, "selector-test").unwrap();
        let cache = temp.path().join("cache");
        let endpoint = crate::endpoint::bind(&cache, &root).unwrap();
        let state = StudioState::new(
            &root,
            cache,
            endpoint.record,
            endpoint.directory,
            Arc::new(Broker::new()),
            None,
        )
        .unwrap();
        let app = temp.path().join("Prepared App.app");
        let file = app.join("Contents/Resources/app.asar/dist/index.html");
        {
            let mut m = lock(&state.model).unwrap();
            m.artifact = Some(json!({"id":"fixture","app":app}));
            m.targets.push(Target {
                id: "selected".into(),
                title: "fixture".into(),
                url: url::Url::from_file_path(file).unwrap().into(),
                generation: "document-1".into(),
                backend: "bootstrap".into(),
                backend_instance: "connection".into(),
                capabilities: vec![],
                error: None,
            });
        }
        let request = ExportRequest {
            destination: temp.path().join("Export.app"),
            target: Some("selected".into()),
            generation: Some("document-1".into()),
            origin: None,
            path_suffix: None,
        };
        let resolved = state.resolve_export(request.clone()).unwrap();
        assert_eq!(resolved.origin.as_deref(), Some("file://"));
        assert_eq!(
            resolved.path_suffix.as_deref(),
            Some("/Contents/Resources/app.asar/dist/index.html")
        );
        let mut stale = request.clone();
        stale.generation = Some("previous-document".into());
        assert!(state.resolve_export(stale).is_err());
        lock(&state.model).unwrap().targets[0].url = "file:///unrelated/index.html".into();
        assert!(state.resolve_export(request.clone()).is_err());
        lock(&state.model).unwrap().targets[0].url = "app://./index.html#/route".into();
        let resolved = state.resolve_export(request).unwrap();
        assert_eq!(resolved.origin.as_deref(), Some("app://."));
        assert_eq!(resolved.path_suffix.as_deref(), Some("/index.html"));
    }
}
