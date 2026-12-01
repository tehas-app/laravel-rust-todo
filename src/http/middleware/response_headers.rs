use laravel::http::{Next, middleware};
use laravel::prelude::*;

/// Every script the built page loads is an external module and every style a stylesheet, so nothing needs
/// 'unsafe-inline'. The Vite dev server injects inline scripts and serves from another port, so local is exempt...
const CONTENT_SECURITY_POLICY: &str = "default-src 'self'; script-src 'self'; style-src 'self'; \
    img-src 'self' data:; connect-src 'self'; form-action 'self'; base-uri 'none'; object-src 'none'; \
    frame-ancestors 'none'";

/// Laravel's own `SecurityHeaders` adds `nosniff` and keeps any `X-Frame-Options` set here.
#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let is_api = request.resembles("api/*");
    let response = next.run(request).await;

    let is_cacheable = !is_api && response.status().as_u16() < 400;

    let mut response = response.with_headers([
        ("x-frame-options", "DENY"),
        ("referrer-policy", "strict-origin-when-cross-origin"),
        ("cross-origin-opener-policy", "same-origin"),
        ("cross-origin-resource-policy", "same-origin"),
    ]);

    if !is_cacheable {
        response = response.with_header("cache-control", "no-store");
    }

    if !laravel::config().app.env.is_local() {
        response = response.with_header("content-security-policy", CONTENT_SECURITY_POLICY);
    }

    response
}
