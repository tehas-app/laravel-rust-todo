use laravel::http::{Method, Next, middleware};
use laravel::prelude::*;

/// The `api` group has no session and so no CSRF check. With no cookies there's nothing for a forged request to
/// ride on, but a page on another site can still drive a visitor's browser into changing the list: `POST
/// /api/todos/{id}` carries no body and gets no preflight. So writes must come from our own pages...
#[middleware]
pub async fn same_origin(request: Request, next: Next) -> laravel::Result<Response> {
    if is_write(request.method()) && is_cross_site(&request) {
        laravel::abort!(403, "Cross-site request");
    }

    Ok(next.run(request).await)
}

fn is_write(method: &Method) -> bool {
    [Method::POST, Method::PUT, Method::PATCH, Method::DELETE].contains(method)
}

fn is_cross_site(request: &Request) -> bool {
    // "none" is a typed URL or a bookmark. "same-site" is a neighbouring subdomain, which still isn't us...
    if let Some(site) = request.header("sec-fetch-site") {
        return site != "same-origin" && site != "none";
    }

    // Hosts rather than whole origins, since a TLS-terminating proxy leaves the app on http while the browser says
    // https. A client sending neither header, such as curl, isn't a browser being steered...
    request
        .header("origin")
        .is_some_and(|origin| is_foreign_origin(origin, request.header("host")))
}

/// "null" comes from a sandboxed frame or a cross-site redirect, and has no host to match...
fn is_foreign_origin(origin: &str, host: Option<&str>) -> bool {
    let origin_host = origin.split_once("://").map(|(_, host)| host);

    origin_host.is_none() || origin_host != host
}

#[cfg(test)]
mod tests {
    use super::is_foreign_origin;

    #[test]
    fn origins_are_matched_on_host_and_port_only() {
        assert!(!is_foreign_origin("http://localhost:8000", Some("localhost:8000")));
        assert!(!is_foreign_origin("https://todo.example", Some("todo.example")));
    }

    #[test]
    fn other_hosts_and_opaque_origins_are_foreign() {
        assert!(is_foreign_origin("https://evil.example", Some("todo.example")));
        assert!(is_foreign_origin("http://localhost:9000", Some("localhost:8000")));
        assert!(is_foreign_origin("null", Some("todo.example")));
        assert!(is_foreign_origin("https://todo.example", None));
    }
}
