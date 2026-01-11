use http::header::HeaderValue;
use hyper::Request;
use once_cell::sync::Lazy;
use regex::Regex;

/// Metadata extracted from an HLS request URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HlsType {
    /// The Playlist file (.m3u8).
    Manifest,
    /// A Media Segment (.ts or .aac).
    Segment,
    /// Encryption Key file.
    Key,
    /// Not HLS
    Unknown,
}

impl HlsType {
    /// Returns the standard MIME type for this HLS asset.
    pub fn content_type(&self) -> &'static str {
        match self {
            HlsType::Manifest => "application/vnd.apple.mpegurl",
            HlsType::Segment => "video/mp2t",
            HlsType::Key => "application/octet-stream",
            HlsType::Unknown => "application/octet-stream",
        }
    }

    /// Returns optimized Cache-Control directives
    ///
    /// Strategy:
    /// - Manifests: Cache briefly but revalidate
    /// - Segments: Cache aggressively (they never change)
    pub fn cache_control(&self) -> &'static str {
        match self {
            HlsType::Manifest => "public, max-age=2, stale-while-revalidate=5, stale-if-error=3600",
            HlsType::Segment => "public, max-age=86400, immutable",
            HlsType::Key => "private, no-store, no-cache",
            HlsType::Unknown => "",
        }
    }
}

/// Analyzes a URL to determine if it is HLS and what type it is.
pub fn analyze_request<B>(req: &Request<B>) -> HlsType {
    let path = req.uri().path();

    // Fast path: Check extensions without Regex first
    let ext = path.rsplit('.').next().unwrap_or("");

    match ext {
        "m3u8" => HlsType::Manifest,
        "ts" | "aac" => HlsType::Segment,
        "key" => HlsType::Key,
        _ => HlsType::Unknown,
    }
}

/// Attempts to extract video resolution/quality from the filename.
///
/// Looks for patterns like:
/// - stream_1080p.m3u8
/// - 720p.ts
/// - chunk_2500k.m3u8
pub fn extract_quality(path: &str) -> Option<String> {
    let path = path.to_lowercase();

    // Regex for resolution / bitrate patterns
    static RES_REGEX: Lazy<Regex> =
        Lazy::new(|| Regex::new(r"(\d{3,4}p|4k|8k|\d{3,4}x\d{3,4}|[\d\.]+[km])").unwrap());

    RES_REGEX
        .captures(&path)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_string())
}

/// Modifies a request to ensure it has the correct Accept headers for HLS
pub fn normalize_request<B>(mut req: Request<B>) -> Request<B> {
    let path = req.uri().path();

    if path.ends_with(".m3u8") {
        req.headers_mut()
            .entry("Accept")
            .or_insert(HeaderValue::from_static(
                "application/vnd.apple.mpegurl, application/json, text/plain",
            ));
    }

    req
}
