//! Adapt padded GitHub release tags to the updater's canonical version parser.
//! Package checksums, signatures, names and download URLs remain unchanged.
use anyhow::{Context, Result, ensure};
use fastframe_update::{Request, Response, Transport};
use std::io::{Cursor, Read};

pub(super) struct Versions<T>(pub T);
const API: &str = "https://api.github.com/repos/Omnicode786/alam-ki-chats/releases/";
const MAX_METADATA: u64 = 1024 * 1024;

fn padded_url(url: &str) -> Option<String> {
    let version = url.strip_prefix(API)?.strip_prefix("tags/v")?;
    let displayed = crate::version::display(version);
    (displayed != version && crate::version::canonical(version).is_some())
        .then(|| format!("{API}tags/v{displayed}"))
}

impl<T: Transport> Transport for Versions<T> {
    fn get(&self, request: &Request<'_>) -> Result<Response> {
        let mut response = self.0.get(request)?;
        // Accept canonical tags too. Only retry a missing canonical tag, never
        // an authentication, network or server error, and never a package URL.
        if response.status == 404
            && let Some(url) = padded_url(request.url)
        {
            response = self.0.get(&Request {
                url: &url,
                ..*request
            })?;
        }
        let metadata = request
            .url
            .strip_prefix(API)
            .is_some_and(|path| path == "latest" || path.starts_with("tags/"));
        if response.status == 200 && metadata {
            let mut bytes = Vec::new();
            response
                .body
                .take(MAX_METADATA + 1)
                .read_to_end(&mut bytes)?;
            ensure!(
                bytes.len() as u64 <= MAX_METADATA,
                "Release metadata exceeds the limit"
            );
            let mut value: serde_json::Value =
                serde_json::from_slice(&bytes).context("Invalid release metadata")?;
            if let Some(tag) = value.get_mut("tag_name")
                && let Some(canonical) = tag
                    .as_str()
                    .and_then(|tag| tag.strip_prefix('v'))
                    .and_then(crate::version::canonical)
            {
                *tag = serde_json::Value::String(format!("v{canonical}"));
            }
            response.body = Box::new(Cursor::new(serde_json::to_vec(&value)?));
        }
        Ok(response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Fixture(std::sync::Mutex<Vec<String>>);
    impl Transport for Fixture {
        fn get(&self, request: &Request<'_>) -> Result<Response> {
            self.0.lock().unwrap().push(request.url.to_owned());
            if request.url.ends_with("tags/v0.0.2") {
                return Ok(Response {
                    status: 404,
                    location: None,
                    body: Box::new(Cursor::new(Vec::<u8>::new())),
                });
            }
            Ok(Response::ok(Cursor::new(br#"{"tag_name":"v0.0.02","assets":[{"name":"checksums.txt.sig","browser_download_url":"https://github.com/Omnicode786/alam-ki-chats/releases/download/v0.0.02/checksums.txt.sig"}]}"#.to_vec())))
        }
    }
    #[test]
    fn padded_tags_work_without_altering_signed_asset_identity_or_locations() {
        let adapter = Versions(Fixture(Default::default()));
        let url = format!("{API}tags/v0.0.2");
        let mut response = adapter
            .get(&Request {
                url: &url,
                accept: "application/json",
                user_agent: "fixture",
            })
            .unwrap();
        let mut body = String::new();
        response.body.read_to_string(&mut body).unwrap();
        assert!(body.contains("\"tag_name\":\"v0.0.2\""));
        assert!(body.contains("/download/v0.0.02/checksums.txt.sig"));
        assert_eq!(
            adapter.0.0.lock().unwrap().as_slice(),
            &[format!("{API}tags/v0.0.2"), format!("{API}tags/v0.0.02")]
        );
        assert!(padded_url("https://github.com/file/v0.0.2.zip").is_none());
    }
}
