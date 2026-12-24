use std::sync::Arc;

use eggsearch::core::batch_fetch::{BatchFetchItem, SiteQueryNormalization};
use eggsearch::core::config::AppConfig;
use eggsearch::mcp::state::ServerState;
use eggsearch::mcp::tools::{run_batch_fetch, BatchFetchArgs};
use httpmock::prelude::*;
use serde_json::Value;

fn state_with_localhost() -> Arc<ServerState> {
    let mut config = AppConfig::default();
    config.fetch.allow_localhost = true;
    config.fetch.allow_private_network = true;
    Arc::new(ServerState::build(config).expect("state builds"))
}

async fn discover(
    url: String,
    limit: Option<usize>,
    link_discovery: bool,
    normalize_query: Option<SiteQueryNormalization>,
) -> Value {
    discover_with_subdomains(url, limit, link_discovery, normalize_query, false).await
}

async fn discover_with_subdomains(
    url: String,
    limit: Option<usize>,
    link_discovery: bool,
    normalize_query: Option<SiteQueryNormalization>,
    include_subdomains: bool,
) -> Value {
    run_batch_fetch(
        state_with_localhost(),
        BatchFetchArgs {
            items: vec![BatchFetchItem::Site {
                url,
                limit,
                include_subdomains: Some(include_subdomains),
                link_discovery: Some(link_discovery),
                normalize_query,
            }],
            ..Default::default()
        },
    )
    .await
    .expect("site discovery request succeeds")
}

fn origin(server: &MockServer) -> String {
    server.url("/").trim_end_matches('/').to_string()
}

fn site_map(response: &Value) -> &Value {
    &response["results"][0]["response"]["site_map"]
}

fn mock_single_sitemap(server: &MockServer, base: &str, body: Vec<u8>) {
    let robots_body = format!("User-agent: *\nSitemap: {base}/sitemap.xml\n");
    server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(robots_body);
    });
    server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200).body(body);
    });
}

#[tokio::test]
async fn site_discovery_is_deterministic_and_never_fetches_discovered_urls() {
    let server = MockServer::start();
    let base = origin(&server);
    let robots_body = include_str!("fixtures/site_map/robots_sitemap.txt")
        .replace("{{SITEMAP_URL}}", &format!("{base}/sitemap.xml"));
    let sitemap_body = include_str!("fixtures/site_map/plain.xml")
        .replace("{{ORIGIN}}", &base)
        .replace(
            &format!("{base}/from-map/z"),
            &format!("{base}/docs/from-map/z"),
        )
        .replace(
            &format!("{base}/private/sitemap-only"),
            &format!("{base}/docs/private/sitemap-only"),
        );
    let robots = server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200)
            .header("content-type", "text/plain")
            .body(robots_body);
    });
    let sitemap = server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body(sitemap_body);
    });
    let page = server.mock(|when, then| {
        when.method(GET).path("/docs/");
        then.status(200)
            .header("content-type", "text/html")
            .body("<html><body><a href='/docs/from-map/a'>A</a><a href='/docs/from-page/c?z=1#top'>C</a><a href='/docs/from-map/z?b=2&amp;a=1'>duplicate</a></body></html>");
    });
    let discovered_a = server.mock(|when, then| {
        when.method(GET).path("/docs/from-map/a");
        then.status(200).body("must not be fetched");
    });
    let discovered_c = server.mock(|when, then| {
        when.method(GET).path("/docs/from-page/c");
        then.status(200).body("must not be fetched");
    });
    let discovered_z = server.mock(|when, then| {
        when.method(GET).path("/docs/from-map/z");
        then.status(200).body("must not be fetched");
    });

    let first = discover(
        format!("{base}/docs/"),
        None,
        true,
        Some(SiteQueryNormalization::Keep),
    )
    .await;
    let second = discover(
        format!("{base}/docs/"),
        None,
        true,
        Some(SiteQueryNormalization::Keep),
    )
    .await;
    let map = site_map(&first);
    assert_eq!(map, site_map(&second));
    let urls = map["urls"].as_array().expect("URL inventory");
    let url_values = urls
        .iter()
        .map(|entry| entry["url"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert!(url_values
        .iter()
        .any(|url| url.ends_with("/docs/private/sitemap-only")));
    assert!(url_values
        .iter()
        .any(|url| url.ends_with("/docs/from-map/z?b=2&a=1")));
    assert!(url_values
        .iter()
        .any(|url| url.ends_with("/docs/from-page/c?z=1")));
    assert_eq!(map["scope"], "/docs/");
    assert_eq!(map["counts"]["out_of_scope_skipped"], 0);
    assert_eq!(map["counts"]["duplicates"], 1, "site map: {map}");
    assert_eq!(map["counts"]["link"], 2);
    assert_eq!(map["counts"]["sitemap"], 2);
    assert!(!map["truncated"].as_bool().unwrap());
    assert_eq!(robots.calls(), 2);
    assert_eq!(sitemap.calls(), 2);
    assert_eq!(page.calls(), 2);
    assert_eq!(discovered_a.calls(), 0);
    assert_eq!(discovered_c.calls(), 0);
    assert_eq!(discovered_z.calls(), 0);
}

#[tokio::test]
async fn site_discovery_follows_one_sitemap_index_level_and_fallbacks() {
    let server = MockServer::start();
    let base = origin(&server);
    let robots = server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(404);
    });
    let index_body = include_str!("fixtures/site_map/index.xml").replace("{{ORIGIN}}", &base);
    let index = server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body(index_body);
    });
    let alternate = server.mock(|when, then| {
        when.method(GET).path("/sitemap_index.xml");
        then.status(404);
    });
    let child_body = include_str!("fixtures/site_map/child.xml").replace("{{ORIGIN}}", &base);
    let child = server.mock(|when, then| {
        when.method(GET).path("/child.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body(child_body);
    });
    let target = server.mock(|when, then| {
        when.method(GET).path("/child-target");
        then.status(200).body("must not be fetched");
    });

    let response = discover(format!("{base}/"), None, false, None).await;
    let map = site_map(&response);
    assert_eq!(map["sitemap_index_used"], true);
    assert_eq!(map["robots_sitemaps"], 0);
    assert_eq!(map["urls"][0]["url"], format!("{base}/child-target"));
    assert_eq!(robots.calls(), 1);
    assert_eq!(index.calls(), 1);
    assert_eq!(alternate.calls(), 1);
    assert_eq!(child.calls(), 1);
    assert_eq!(target.calls(), 0);
}

#[tokio::test]
async fn site_discovery_does_not_recurse_into_a_child_index() {
    let server = MockServer::start();
    let base = origin(&server);
    let robots = server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(404);
    });
    let index_body = include_str!("fixtures/site_map/index.xml")
        .replace("/child.xml", "/child-index.xml")
        .replace("{{ORIGIN}}", &base);
    let index = server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body(index_body);
    });
    let alternate = server.mock(|when, then| {
        when.method(GET).path("/sitemap_index.xml");
        then.status(404);
    });
    let child_index_body =
        include_str!("fixtures/site_map/child_index.xml").replace("{{ORIGIN}}", &base);
    let child_index = server.mock(|when, then| {
        when.method(GET).path("/child-index.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body(child_index_body);
    });
    let grandchild = server.mock(|when, then| {
        when.method(GET).path("/grandchild.xml");
        then.status(200).body("must not be fetched");
    });

    let response = discover(format!("{base}/"), None, false, None).await;
    let map = site_map(&response);
    assert_eq!(map["sitemap_index_used"], true);
    assert_eq!(map["truncated"], true);
    assert_eq!(robots.calls(), 1);
    assert_eq!(index.calls(), 1);
    assert_eq!(alternate.calls(), 1);
    assert_eq!(child_index.calls(), 1);
    assert_eq!(grandchild.calls(), 0);
}

#[tokio::test]
async fn site_discovery_rejects_cross_origin_targets_and_malformed_xml() {
    let server = MockServer::start();
    let other = MockServer::start();
    let base = origin(&server);
    let other_base = origin(&other);
    let robots_body = include_str!("fixtures/site_map/robots_two_sitemaps.txt")
        .replace("{{SITEMAP_URL}}", &format!("{base}/sitemap.xml"))
        .replace(
            "{{CROSS_SITEMAP_URL}}",
            &format!("{other_base}/external.xml"),
        );
    let robots = server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200)
            .header("content-type", "text/plain")
            .body(robots_body);
    });
    let cross_body =
        include_str!("fixtures/site_map/cross_origin.xml").replace("{{OTHER_ORIGIN}}", &other_base);
    let sitemap = server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body(cross_body);
    });
    let external_sitemap = other.mock(|when, then| {
        when.method(GET).path("/external.xml");
        then.status(200).body("must not be fetched");
    });
    let external_page = other.mock(|when, then| {
        when.method(GET).path("/not-contacted");
        then.status(200).body("must not be fetched");
    });
    let entry = server.mock(|when, then| {
        when.method(GET).path("/entry");
        then.status(200)
            .body("must not be fetched when link discovery is disabled");
    });

    let response = discover(format!("{base}/"), None, false, None).await;
    let map = site_map(&response);
    assert_eq!(map["counts"]["cross_origin_skipped"], 2);
    assert_eq!(map["counts"]["total"], 0);
    assert_eq!(map["empty_state_reason"], "sitemap_empty");
    assert_eq!(
        response["results"][0]["response"]["warnings"][0],
        "site_map_sitemap_empty: no in-scope sitemap URLs were found"
    );
    assert_eq!(robots.calls(), 1);
    assert_eq!(sitemap.calls(), 1);
    assert_eq!(external_sitemap.calls(), 0);
    assert_eq!(external_page.calls(), 0);
    assert_eq!(entry.calls(), 0);

    let malformed_server = MockServer::start();
    let malformed_base = origin(&malformed_server);
    let malformed_robots_body = include_str!("fixtures/site_map/robots_sitemap.txt")
        .replace("{{SITEMAP_URL}}", &format!("{malformed_base}/sitemap.xml"));
    malformed_server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(malformed_robots_body);
    });
    let malformed_body =
        include_str!("fixtures/site_map/malformed.xml").replace("{{ORIGIN}}", &malformed_base);
    malformed_server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body(malformed_body);
    });
    let malformed_response = discover(format!("{malformed_base}/"), None, false, None).await;
    assert_eq!(malformed_response["results"][0]["ok"], true);
    assert_eq!(
        site_map(&malformed_response)["empty_state_reason"],
        "parse_break"
    );
    assert_eq!(
        malformed_response["results"][0]["response"]["warnings"][0],
        "site_map_parse_break: sitemap XML could not be parsed"
    );
}

#[tokio::test]
async fn site_discovery_parses_bom_prefixed_xml_sitemap() {
    let server = MockServer::start();
    let base = origin(&server);
    let mut body = vec![0xef, 0xbb, 0xbf];
    body.extend_from_slice(
        format!("<urlset><url><loc>{base}/bom-xml</loc></url></urlset>").as_bytes(),
    );
    mock_single_sitemap(&server, &base, body);

    let response = discover(format!("{base}/"), None, false, None).await;
    let map = site_map(&response);
    assert_eq!(map["counts"]["sitemap_documents_seen"], 1);
    assert_eq!(map["counts"]["sitemap_entries_seen"], 1);
    assert_eq!(map["counts"]["sitemap"], 1);
    assert_eq!(map["urls"][0]["url"], format!("{base}/bom-xml"));
    assert_eq!(map["urls"][0]["source"], "sitemap");
    assert!(map["empty_state_reason"].is_null());
    assert!(response["results"][0]["response"]["warnings"].is_null());
}

#[tokio::test]
async fn site_discovery_admits_the_first_url_in_a_bom_prefixed_text_sitemap() {
    let server = MockServer::start();
    let base = origin(&server);
    let mut body = vec![0xef, 0xbb, 0xbf];
    body.extend_from_slice(format!("{base}/bom-text\n").as_bytes());
    mock_single_sitemap(&server, &base, body);

    let response = discover(format!("{base}/"), None, false, None).await;
    let map = site_map(&response);
    assert_eq!(map["counts"]["sitemap_documents_seen"], 1);
    assert_eq!(map["counts"]["sitemap_entries_seen"], 1);
    assert_eq!(map["urls"][0]["url"], format!("{base}/bom-text"));
    assert!(response["results"][0]["response"]["warnings"].is_null());
}

#[tokio::test]
async fn site_discovery_treats_a_comment_first_url_list_as_text() {
    let server = MockServer::start();
    let base = origin(&server);
    mock_single_sitemap(
        &server,
        &base,
        format!("<!-- generated -->\n{base}/comment-first\n").into_bytes(),
    );

    let response = discover(format!("{base}/"), None, false, None).await;
    let map = site_map(&response);
    assert_eq!(map["counts"]["sitemap_documents_seen"], 1);
    assert_eq!(map["counts"]["sitemap_entries_seen"], 1);
    assert_eq!(map["urls"][0]["url"], format!("{base}/comment-first"));
    assert!(map["empty_state_reason"].is_null());
    assert!(response["results"][0]["response"]["warnings"].is_null());
}

#[tokio::test]
async fn site_discovery_parses_xml_with_a_leading_comment() {
    let server = MockServer::start();
    let base = origin(&server);
    mock_single_sitemap(
        &server,
        &base,
        format!("<!-- generated -->\n<urlset><url><loc>{base}/commented-xml</loc></url></urlset>")
            .into_bytes(),
    );

    let response = discover(format!("{base}/"), None, false, None).await;
    let map = site_map(&response);
    assert_eq!(map["counts"]["sitemap_documents_seen"], 1);
    assert_eq!(map["counts"]["sitemap_entries_seen"], 1);
    assert_eq!(map["urls"][0]["url"], format!("{base}/commented-xml"));
    assert!(response["results"][0]["response"]["warnings"].is_null());
}

#[tokio::test]
async fn site_discovery_counts_a_whitespace_only_sitemap_as_an_empty_document() {
    let server = MockServer::start();
    let base = origin(&server);
    mock_single_sitemap(&server, &base, b" \n\t\r\n".to_vec());

    let response = discover(format!("{base}/"), None, false, None).await;
    let map = site_map(&response);
    assert_eq!(map["counts"]["sitemap_documents_seen"], 1);
    assert_eq!(map["counts"]["sitemap_entries_seen"], 0);
    assert_eq!(map["counts"]["sitemap"], 0);
    assert_eq!(map["urls"].as_array().unwrap().len(), 0);
    assert_eq!(map["empty_state_reason"], "sitemap_empty");
    assert_eq!(
        response["results"][0]["response"]["warnings"][0],
        "site_map_sitemap_empty: no in-scope sitemap URLs were found"
    );
}

#[tokio::test]
async fn site_discovery_keeps_unrecognized_malformed_xml_as_parse_break() {
    let server = MockServer::start();
    let base = origin(&server);
    mock_single_sitemap(&server, &base, b"<not-a-sitemap>".to_vec());

    let response = discover(format!("{base}/"), None, false, None).await;
    assert_eq!(site_map(&response)["empty_state_reason"], "parse_break");
    assert_eq!(
        response["results"][0]["response"]["warnings"][0],
        "site_map_parse_break: sitemap XML could not be parsed"
    );
}

#[tokio::test]
async fn site_discovery_parses_plain_text_sitemap_and_scopes_each_entry() {
    let server = MockServer::start();
    let base = origin(&server);
    let robots_body = format!("User-agent: *\nSitemap: {base}/sitemap.txt\n");
    server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(robots_body);
    });
    server.mock(|when, then| {
        when.method(GET).path("/sitemap.txt");
        then.status(200).body(format!(
            "# sitemap entries\n\n{base}/book/chapter-one.html\n{base}/stable/1.90.0/\n{base}/book/chapter-two.html\n{base}/stable/1.89.0/\n{base}/book/appendix.html\n{base}/stable/1.88.0/\n"
        ));
    });

    let response = discover(format!("{base}/book/"), None, false, None).await;
    let map = site_map(&response);
    assert_eq!(map["counts"]["sitemap_documents_seen"], 1);
    assert_eq!(map["counts"]["sitemap_entries_seen"], 6);
    assert_eq!(map["counts"]["out_of_scope_skipped"], 3);
    assert_eq!(map["counts"]["sitemap"], 3);
    assert_eq!(map["urls"].as_array().unwrap().len(), 3);
    assert!(map["urls"]
        .as_array()
        .unwrap()
        .iter()
        .all(|entry| entry["source"] == "sitemap"));
    assert!(map["empty_state_reason"].is_null());
    assert!(response["results"][0]["response"]["warnings"].is_null());
}

#[tokio::test]
async fn site_discovery_reports_unsupported_text_format() {
    let server = MockServer::start();
    let base = origin(&server);
    let robots_body = format!("User-agent: *\nSitemap: {base}/sitemap.txt\n");
    server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(robots_body);
    });
    server.mock(|when, then| {
        when.method(GET).path("/sitemap.txt");
        then.status(200).body(vec![0x00, 0xff, 0x1b]);
    });

    let response = discover(format!("{base}/"), None, false, None).await;
    assert_eq!(
        site_map(&response)["empty_state_reason"],
        "sitemap_format_unsupported"
    );
    assert_eq!(
        response["results"][0]["response"]["warnings"][0],
        "site_map_sitemap_format_unsupported: sitemap is neither supported XML nor a plain-text URL list"
    );
}

#[tokio::test]
async fn site_discovery_refuses_gzip_and_reports_url_limit_and_xml_depth_truncation() {
    let gzip_server = MockServer::start();
    let gzip_base = origin(&gzip_server);
    let gzip_robots_body = include_str!("fixtures/site_map/robots_gzip.txt")
        .replace("{{SITEMAP_URL}}", &format!("{gzip_base}/sitemap.xml.gz"));
    gzip_server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(gzip_robots_body);
    });
    let gzip = gzip_server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml.gz");
        then.status(200).body("must not be fetched");
    });
    let gzip_response = discover(format!("{gzip_base}/"), None, false, None).await;
    assert_eq!(gzip_response["results"][0]["ok"], true);
    assert_eq!(
        site_map(&gzip_response)["empty_state_reason"],
        "entry_unavailable"
    );
    assert_eq!(
        gzip_response["results"][0]["response"]["warnings"][0],
        "site_map_entry_unavailable: a required robots, sitemap, or entry-page read was unavailable"
    );
    assert_eq!(gzip.calls(), 0);

    let limit_server = MockServer::start();
    let limit_base = origin(&limit_server);
    let limit_robots_body = include_str!("fixtures/site_map/robots_sitemap.txt")
        .replace("{{SITEMAP_URL}}", &format!("{limit_base}/sitemap.xml"));
    limit_server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(limit_robots_body);
    });
    let limit_body =
        include_str!("fixtures/site_map/over_limit.xml").replace("{{ORIGIN}}", &limit_base);
    limit_server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body(limit_body);
    });
    let limit_response = discover(format!("{limit_base}/"), Some(2), false, None).await;
    let limited = site_map(&limit_response);
    assert_eq!(limited["counts"]["total"], 2);
    assert_eq!(limited["truncated"], true);

    let depth_server = MockServer::start();
    let depth_base = origin(&depth_server);
    let depth_robots_body = include_str!("fixtures/site_map/robots_sitemap.txt")
        .replace("{{SITEMAP_URL}}", &format!("{depth_base}/sitemap.xml"));
    depth_server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(depth_robots_body);
    });
    let mut deep_xml = String::from("<urlset>");
    for _ in 0..32 {
        deep_xml.push_str("<node>");
    }
    for _ in 0..32 {
        deep_xml.push_str("</node>");
    }
    deep_xml.push_str("</urlset>");
    depth_server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body(deep_xml);
    });
    let depth_response = discover(format!("{depth_base}/"), None, false, None).await;
    assert_eq!(site_map(&depth_response)["truncated"], true);
}

#[tokio::test]
async fn site_discovery_query_drop_collapses_duplicate_urls() {
    let server = MockServer::start();
    let base = origin(&server);
    let robots_body = include_str!("fixtures/site_map/robots_sitemap.txt")
        .replace("{{SITEMAP_URL}}", &format!("{base}/sitemap.xml"));
    server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(robots_body);
    });
    let duplicate_body =
        include_str!("fixtures/site_map/duplicates.xml").replace("{{ORIGIN}}", &base);
    server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body(duplicate_body);
    });
    let target = server.mock(|when, then| {
        when.method(GET).path("/duplicate");
        then.status(200).body("must not be fetched");
    });

    let response = discover(
        format!("{base}/"),
        None,
        false,
        Some(SiteQueryNormalization::Drop),
    )
    .await;
    let map = site_map(&response);
    assert_eq!(map["urls"].as_array().unwrap().len(), 1);
    assert_eq!(map["urls"][0]["url"], format!("{base}/duplicate"));
    assert_eq!(map["counts"]["duplicates"], 1);
    assert_eq!(target.calls(), 0);
}

#[tokio::test]
async fn site_discovery_admits_apex_sitemap_urls_and_refuses_other_origins() {
    let server = MockServer::start();
    let base = origin(&server);
    let www_base = base.replace("127.0.0.1", "www.localhost");
    let apex_base = base.replace("127.0.0.1", "localhost");
    let port = base.rsplit(':').next().unwrap().parse::<u16>().unwrap();
    let other_port = if port == u16::MAX { port - 1 } else { port + 1 };
    let robots_body = include_str!("fixtures/site_map/robots_sitemap.txt")
        .replace("{{SITEMAP_URL}}", &format!("{www_base}/sitemap-start.xml"));
    server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(robots_body);
    });
    let redirect = server.mock(|when, then| {
        when.method(GET).path("/sitemap-start.xml");
        then.status(301)
            .header("location", format!("{apex_base}/sitemap.xml"));
    });
    let sitemap_body = format!(
        "<urlset><url><loc>{apex_base}/found-one</loc></url><url><loc>{apex_base}/found-two</loc></url><url><loc>http://other.com:{port}/elsewhere</loc></url><url><loc>https://localhost:{port}/different-scheme</loc></url><url><loc>http://localhost:{other_port}/different-port</loc></url></urlset>"
    );
    let sitemap = server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body(sitemap_body);
    });

    let response = discover(format!("{www_base}/"), None, false, None).await;
    assert_eq!(response["results"][0]["ok"], true);
    let map = site_map(&response);
    assert_eq!(map["origin"], www_base);
    let urls = map["urls"].as_array().expect("URL inventory");
    assert_eq!(urls.len(), 2);
    assert!(urls
        .iter()
        .any(|entry| entry["url"] == format!("{apex_base}/found-one")));
    assert!(urls
        .iter()
        .any(|entry| entry["url"] == format!("{apex_base}/found-two")));
    assert_eq!(map["counts"]["cross_origin_skipped"], 3);
    assert_eq!(redirect.calls(), 1);
    assert_eq!(sitemap.calls(), 1);
}

#[tokio::test]
async fn site_discovery_includes_subdomains_of_entry_and_twin() {
    let server = MockServer::start();
    let base = origin(&server);
    let www_base = base.replace("127.0.0.1", "www.localhost");
    let port = base.rsplit(':').next().unwrap();
    let robots_body = include_str!("fixtures/site_map/robots_sitemap.txt")
        .replace("{{SITEMAP_URL}}", &format!("{www_base}/sitemap.xml"));
    server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(robots_body);
    });
    let sitemap_body = format!(
        "<urlset><url><loc>http://sub.www.localhost:{port}/entry-subdomain</loc></url><url><loc>http://sub.localhost:{port}/twin-subdomain</loc></url></urlset>"
    );
    server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body(sitemap_body);
    });

    let response = discover_with_subdomains(format!("{www_base}/"), None, false, None, true).await;
    let map = site_map(&response);
    let urls = map["urls"].as_array().expect("URL inventory");
    assert_eq!(urls.len(), 2);
    assert_eq!(map["counts"]["cross_origin_skipped"], 0);
}

#[tokio::test]
async fn site_discovery_follows_one_www_to_apex_sitemap_redirect() {
    let server = MockServer::start();
    let base = origin(&server);
    let www_base = base.replace("127.0.0.1", "www.localhost");
    let apex_base = base.replace("127.0.0.1", "localhost");
    let robots_body = include_str!("fixtures/site_map/robots_sitemap.txt")
        .replace("{{SITEMAP_URL}}", &format!("{www_base}/sitemap-start.xml"));
    server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(robots_body);
    });
    let redirect = server.mock(|when, then| {
        when.method(GET).path("/sitemap-start.xml");
        then.status(301)
            .header("location", format!("{apex_base}/sitemap.xml"));
    });
    let sitemap_body = format!("<urlset><url><loc>{www_base}/found</loc></url></urlset>");
    let sitemap = server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body(sitemap_body);
    });

    let response = discover(format!("{www_base}/"), None, false, None).await;
    assert_eq!(response["results"][0]["ok"], true);
    assert_eq!(site_map(&response)["urls"].as_array().unwrap().len(), 1);
    assert_eq!(
        site_map(&response)["urls"][0]["url"],
        format!("{www_base}/found")
    );
    assert_eq!(redirect.calls(), 1);
    assert_eq!(sitemap.calls(), 1);
}

#[tokio::test]
async fn site_discovery_refuses_a_second_www_to_apex_site_map_transition() {
    let server = MockServer::start();
    let base = origin(&server);
    let www_base = base.replace("127.0.0.1", "www.localhost");
    let apex_base = base.replace("127.0.0.1", "localhost");
    let robots_body = include_str!("fixtures/site_map/robots_sitemap.txt")
        .replace("{{SITEMAP_URL}}", &format!("{www_base}/sitemap-start.xml"));
    server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(robots_body);
    });
    let first = server.mock(|when, then| {
        when.method(GET).path("/sitemap-start.xml");
        then.status(301)
            .header("location", format!("{apex_base}/sitemap-middle.xml"));
    });
    let second = server.mock(|when, then| {
        when.method(GET).path("/sitemap-middle.xml");
        then.status(302)
            .header("location", format!("{www_base}/sitemap-final.xml"));
    });
    let final_sitemap = server.mock(|when, then| {
        when.method(GET).path("/sitemap-final.xml");
        then.status(200).body("<urlset></urlset>");
    });

    let response = discover(format!("{www_base}/"), None, false, None).await;
    assert_eq!(response["results"][0]["ok"], false);
    assert!(response["results"][0]["error"]
        .as_str()
        .unwrap()
        .contains("site_map_cross_origin_redirect"));
    assert_eq!(first.calls(), 1);
    assert_eq!(second.calls(), 1);
    assert_eq!(final_sitemap.calls(), 0);
}

#[tokio::test]
async fn site_discovery_refuses_a_cross_origin_sitemap_redirect() {
    let server = MockServer::start();
    let base = origin(&server);
    let elsewhere = MockServer::start();
    let robots_body = include_str!("fixtures/site_map/robots_sitemap.txt")
        .replace("{{SITEMAP_URL}}", &format!("{base}/sitemap.xml"));
    let robots = server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200)
            .header("content-type", "text/plain")
            .body(robots_body);
    });
    let redirect = server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(302)
            .header("location", elsewhere.url("/sitemap.xml"));
    });
    let crossed = elsewhere.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body("<urlset></urlset>");
    });
    let response = discover(format!("{base}/"), None, false, None).await;
    assert_eq!(response["results"][0]["ok"], false);
    assert!(response["results"][0]["error"]
        .as_str()
        .unwrap()
        .contains("site_map_cross_origin_redirect"));
    assert_eq!(robots.calls(), 1);
    assert_eq!(redirect.calls(), 1);
    assert_eq!(crossed.calls(), 0);
}

#[tokio::test]
async fn site_discovery_scopes_docs_rs_shaped_sitemaps_and_keeps_root_inventory() {
    let server = MockServer::start();
    let base = origin(&server);
    let all_urls = [
        format!("{base}/reqwest/latest/reqwest/"),
        format!("{base}/reqwest/latest/reqwest/struct.Client.html"),
        format!("{base}/reqwest/latest/tokio/"),
        format!("{base}/serde/latest/serde/"),
    ];
    let sitemap_body = format!(
        "<urlset>{}</urlset>",
        all_urls
            .iter()
            .map(|url| format!("<url><loc>{url}</loc></url>"))
            .collect::<String>()
    );
    let robots_body = include_str!("fixtures/site_map/robots_sitemap.txt")
        .replace("{{SITEMAP_URL}}", &format!("{base}/sitemap.xml"));
    server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(robots_body);
    });
    server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body(sitemap_body);
    });

    let scoped = discover(format!("{base}/reqwest/latest/reqwest/"), None, false, None).await;
    let scoped_map = site_map(&scoped);
    let scoped_urls = scoped_map["urls"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["url"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(scoped_map["scope"], "/reqwest/latest/reqwest/");
    assert_eq!(
        scoped_urls,
        vec![all_urls[0].as_str(), all_urls[1].as_str()]
    );
    assert!(all_urls.len() > scoped_urls.len());
    assert!(all_urls.iter().any(|url| url.ends_with("/tokio/")));
    assert_eq!(scoped_map["counts"]["out_of_scope_skipped"], 2);

    let root = discover(format!("{base}/"), None, false, None).await;
    let root_map = site_map(&root);
    let root_urls = root_map["urls"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["url"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert!(root_map["scope"].is_null());
    assert_eq!(root_map["origin"], base);
    assert_eq!(
        root_urls,
        all_urls.iter().map(String::as_str).collect::<Vec<_>>()
    );
}

#[tokio::test]
async fn site_discovery_falls_back_to_scoped_entry_links_when_sitemap_has_no_matches() {
    let server = MockServer::start();
    let base = origin(&server);
    let robots_body = include_str!("fixtures/site_map/robots_sitemap.txt")
        .replace("{{SITEMAP_URL}}", &format!("{base}/sitemap.xml"));
    server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(robots_body);
    });
    let sitemap_body = format!(
        "<urlset><url><loc>{base}/tokio/latest/tokio/</loc></url><url><loc>{base}/reqwest/latest/other.html</loc></url></urlset>"
    );
    server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body(sitemap_body);
    });
    server.mock(|when, then| {
        when.method(GET).path("/reqwest/latest/reqwest/");
        then.status(200)
            .header("content-type", "text/html")
            .body("<html><body><a href='/reqwest/latest/reqwest/struct.Client.html'>in scope</a><a href='/reqwest/latest/unrelated.html'>out of scope</a></body></html>");
    });

    let response = discover(format!("{base}/reqwest/latest/reqwest/"), None, true, None).await;
    let map = site_map(&response);
    assert_eq!(map["scope"], "/reqwest/latest/reqwest/");
    assert_eq!(map["counts"]["sitemap"], 0);
    assert_eq!(map["counts"]["link"], 1);
    assert_eq!(map["counts"]["out_of_scope_skipped"], 3);
    assert_eq!(map["counts"]["anchors_seen"], 2);
    assert_eq!(map["urls"].as_array().unwrap().len(), 1);
    assert_eq!(
        map["urls"][0]["url"],
        format!("{base}/reqwest/latest/reqwest/struct.Client.html")
    );
    assert_eq!(map["urls"][0]["source"], "link");
}

#[tokio::test]
async fn site_discovery_reports_empty_reasons_for_no_links_cross_origin_links_and_unavailable_entry(
) {
    let no_links_server = MockServer::start();
    let no_links_base = origin(&no_links_server);
    no_links_server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(404);
    });
    no_links_server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(404);
    });
    no_links_server.mock(|when, then| {
        when.method(GET).path("/sitemap_index.xml");
        then.status(404);
    });
    no_links_server.mock(|when, then| {
        when.method(GET).path("/");
        then.status(200)
            .header("content-type", "text/html")
            .body("<html><body>no anchors</body></html>");
    });
    let no_links = discover(format!("{no_links_base}/"), None, true, None).await;
    assert_eq!(no_links["results"][0]["ok"], true);
    assert_eq!(site_map(&no_links)["empty_state_reason"], "no_links_found");
    assert_eq!(site_map(&no_links)["counts"]["anchors_seen"], 0);
    assert_eq!(
        no_links["results"][0]["response"]["warnings"][0],
        "site_map_no_links_found: entry page was read but no admissible links were found"
    );

    let cross_links_server = MockServer::start();
    let cross_links_base = origin(&cross_links_server);
    cross_links_server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(404);
    });
    cross_links_server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(404);
    });
    cross_links_server.mock(|when, then| {
        when.method(GET).path("/sitemap_index.xml");
        then.status(404);
    });
    cross_links_server.mock(|when, then| {
        when.method(GET).path("/");
        then.status(200)
            .header("content-type", "text/html")
            .body("<html><body><a href='https://outside.example/a'>outside</a><a href='https://other.example/b'>also outside</a></body></html>");
    });
    let cross_links = discover(format!("{cross_links_base}/"), None, true, None).await;
    assert_eq!(cross_links["results"][0]["ok"], true);
    assert_eq!(
        site_map(&cross_links)["empty_state_reason"],
        "all_links_cross_origin"
    );
    assert_eq!(site_map(&cross_links)["counts"]["anchors_seen"], 2);
    assert_eq!(
        site_map(&cross_links)["counts"]["cross_origin_links_skipped"],
        2
    );
    assert_eq!(
        cross_links["results"][0]["response"]["warnings"][0],
        "site_map_all_links_cross_origin: all extracted entry-page anchors were outside the allowed site boundary"
    );

    let unavailable_server = MockServer::start();
    let unavailable_base = origin(&unavailable_server);
    unavailable_server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(404);
    });
    unavailable_server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(404);
    });
    unavailable_server.mock(|when, then| {
        when.method(GET).path("/sitemap_index.xml");
        then.status(404);
    });
    unavailable_server.mock(|when, then| {
        when.method(GET).path("/missing");
        then.status(404);
    });
    let unavailable = discover(format!("{unavailable_base}/missing"), None, true, None).await;
    assert_eq!(unavailable["results"][0]["ok"], true);
    assert_eq!(
        site_map(&unavailable)["empty_state_reason"],
        "entry_unavailable"
    );
    assert_eq!(
        unavailable["results"][0]["response"]["warnings"][0],
        "site_map_entry_unavailable: a required robots, sitemap, or entry-page read was unavailable"
    );

    let refused_robots_server = MockServer::start();
    let refused_robots_base = origin(&refused_robots_server);
    refused_robots_server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(403);
    });
    let fallback_sitemap = refused_robots_server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200).body("<urlset></urlset>");
    });
    refused_robots_server.mock(|when, then| {
        when.method(GET).path("/");
        then.status(200)
            .header("content-type", "text/html")
            .body("<html><body>page read succeeded</body></html>");
    });
    let refused_robots = discover(format!("{refused_robots_base}/"), None, true, None).await;
    assert_eq!(refused_robots["results"][0]["ok"], true);
    assert_eq!(
        site_map(&refused_robots)["empty_state_reason"],
        "entry_unavailable"
    );
    assert_eq!(fallback_sitemap.calls(), 0);
    assert_eq!(
        refused_robots["results"][0]["response"]["warnings"][0],
        "site_map_entry_unavailable: a required robots, sitemap, or entry-page read was unavailable"
    );
}

fn large_sitemap_body(base: &str, tail_path: &str) -> String {
    let mut body = String::from("<urlset>");
    for index in 0..2_000 {
        body.push_str(&format!("<url><loc>{base}/outside/{index}</loc></url>"));
    }
    body.push_str(&format!("<url><loc>{base}{tail_path}</loc></url></urlset>"));
    body
}

#[tokio::test]
async fn site_discovery_reports_sitemap_read_truncation_for_empty_scoped_inventory() {
    let server = MockServer::start();
    let base = origin(&server);
    let robots_body = include_str!("fixtures/site_map/robots_sitemap.txt")
        .replace("{{SITEMAP_URL}}", &format!("{base}/sitemap.xml"));
    server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(robots_body);
    });
    let sitemap = server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body(large_sitemap_body(&base, "/wanted/late"));
    });

    let response = discover(format!("{base}/wanted/"), None, false, None).await;
    let map = site_map(&response);
    assert_eq!(map["counts"]["sitemap_documents_truncated"], 1);
    assert_eq!(map["counts"]["sitemap"], 0);
    assert_eq!(map["empty_state_reason"], "sitemap_read_truncated");
    assert_eq!(map["truncated"], true);
    assert_eq!(
        response["results"][0]["response"]["warnings"][0],
        "site_map_sitemap_read_truncated: sitemap read cut at the 64 KiB document cap; 1 sitemap document truncated"
    );
    assert_eq!(sitemap.calls(), 1);
}

#[tokio::test]
async fn site_discovery_small_scoped_sitemap_has_no_read_truncation() {
    let server = MockServer::start();
    let base = origin(&server);
    let robots_body = include_str!("fixtures/site_map/robots_sitemap.txt")
        .replace("{{SITEMAP_URL}}", &format!("{base}/sitemap.xml"));
    server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(robots_body);
    });
    let sitemap = server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body(format!(
                "<urlset><url><loc>{base}/wanted/page</loc></url></urlset>"
            ));
    });

    let response = discover(format!("{base}/wanted/"), None, false, None).await;
    let map = site_map(&response);
    assert_eq!(map["counts"]["sitemap_documents_truncated"], 0);
    assert_eq!(map["counts"]["sitemap"], 1);
    assert_eq!(map["urls"].as_array().unwrap().len(), 1);
    assert!(map["empty_state_reason"].is_null());
    assert_eq!(sitemap.calls(), 1);
}

#[tokio::test]
async fn site_discovery_empty_scope_keeps_sitemap_empty_reason() {
    let server = MockServer::start();
    let base = origin(&server);
    let robots_body = include_str!("fixtures/site_map/robots_sitemap.txt")
        .replace("{{SITEMAP_URL}}", &format!("{base}/sitemap.xml"));
    server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(robots_body);
    });
    server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body(format!(
                "<urlset><url><loc>{base}/other/page</loc></url></urlset>"
            ));
    });

    let response = discover(format!("{base}/wanted/"), None, false, None).await;
    let map = site_map(&response);
    assert_eq!(map["counts"]["sitemap_documents_truncated"], 0);
    assert_eq!(map["empty_state_reason"], "sitemap_empty");
    assert_eq!(
        response["results"][0]["response"]["warnings"][0],
        "site_map_sitemap_empty: no in-scope sitemap URLs were found"
    );
}

#[tokio::test]
async fn site_discovery_root_scope_counts_cut_documents_without_empty_reason() {
    let server = MockServer::start();
    let base = origin(&server);
    let robots_body = include_str!("fixtures/site_map/robots_sitemap.txt")
        .replace("{{SITEMAP_URL}}", &format!("{base}/sitemap.xml"));
    server.mock(|when, then| {
        when.method(GET).path("/robots.txt");
        then.status(200).body(robots_body);
    });
    server.mock(|when, then| {
        when.method(GET).path("/sitemap.xml");
        then.status(200)
            .header("content-type", "application/xml")
            .body(large_sitemap_body(&base, "/tail"));
    });

    let response = discover(format!("{base}/"), Some(2), false, None).await;
    let map = site_map(&response);
    assert_eq!(map["counts"]["sitemap_documents_truncated"], 1);
    assert_eq!(map["counts"]["sitemap"], 2);
    assert_eq!(map["urls"].as_array().unwrap().len(), 2);
    assert!(map["empty_state_reason"].is_null());
    assert_eq!(map["truncated"], true);
}
