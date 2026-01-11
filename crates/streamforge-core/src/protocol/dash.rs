use hyper::Request;

/// Classification of DASH (MPEG-DASH) request types.
/// DASH is more complex than HLS as it uses SegmentTemplates or SegmentLists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DashType {
    /// The Manifest file (XML)
    Manifest,
    /// Initialization Segment (Contains metadata like codec info).
    Initialization,
    /// Media Segment (Contains actual video/audio frames).
    MediaSegment,
    /// Unknown.
    Unknown,
}

impl DashType {
    pub fn content_type(&self) -> &'static str {
        match self {
            DashType::Manifest => "application/dash+xml",
            DashType::Initialization | DashType::MediaSegment => "video/mp4", // DASH uses MP4 containers (fMP4)
            DashType::Unknown => "application/octet-stream",
        }
    }

    /// Returns optimized Cache-Control for DASH.
    ///
    /// Strategy:
    /// - Manifests: Similar to HLS, low TTL for live events.
    /// - Init Segments: High TTL (never change).
    /// - Media Segments: High TTL.
    pub fn cache_control(&self) -> &'static str {
        match self {
            DashType::Manifest => "public, max-age=2, stale-while-revalidate=5",
            DashType::Initialization => "public, max-age=86400, immutable",
            DashType::MediaSegment => "public, max-age=86400, immutable",
            DashType::Unknown => "",
        }
    }
}

/// Analyzes a URL to determine DASH asset type.
///
/// Note: DASH often uses SegmentTemplates where the URL is identical for all segments,
/// differentiated by query parameters (e.g, `$Number$`).
/// This implementation covers the common SegmentList/BaseURL patterns.
pub fn analyze_request<B>(req: &Request<B>) -> DashType {
    let path = req.uri().path();
    let ext = path.rsplit('.').next().unwrap_or("");
    let query = req.uri().query().unwrap_or("");

    match ext {
        "mpd" => DashType::Manifest,
        "m4s" => {
            // DASH segments are usually .m4s.
            // Heuristic: if filename contains 'init', it's an init segment.
            if path.to_lowercase().contains("init") {
                DashType::Initialization
            } else {
                DashType::MediaSegment
            }
        }
        _ => {
            // Sometimes segments don't have extensions (e.g generic SegmentTemplate)
            if query.contains("init") || path.contains("init") {
                DashType::Initialization
            } else if query.contains("segment") {
                DashType::MediaSegment
            } else {
                DashType::Unknown
            }
        }
    }
}

/// Creative Feature: Parses the Representation ID from the URL for analytics.
/// Common patterns: `.../video/rep1/...` or `...?RepresentationID=...`
pub fn extract_representaton_id(uri: &http::Uri) -> Option<String> {
    // Check query string first (DASH standard for SegmentTemplates)
    if let Some(q) = uri.query() {
        if let Some(id_part) = q.split('&').find(|s| s.starts_with("RepresentationID=")) {
            return Some(id_part.split('=').nth(1)?.to_string());
        }
    }

    // Fallback: Try to find a pattern in the path (e.g., "rep_5000kbps")
    let path = uri.path().to_lowercase();
    let parts: Vec<&str> = path.split('/').collect();

    // Look for the directory just before the filename
    if parts.len() > 1 {
        return Some(parts[parts.len() - 2].to_string());
    }
    None
}
