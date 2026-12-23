//! Crawler-facing files generated from the configured canonical base URL.

pub fn sitemap(base_url: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n\
  <url>\n\
    <loc>{base_url}/</loc>\n\
  </url>\n\
</urlset>\n"
    )
}

pub fn robots(base_url: &str) -> String {
    format!("User-agent: *\nAllow: /\n\nSitemap: {base_url}/sitemap.xml\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sitemap_lists_the_single_canonical_page() {
        let xml = sitemap("https://luisfontecilla.cl");
        assert_eq!(xml.matches("<url>").count(), 1);
        assert!(xml.contains("<loc>https://luisfontecilla.cl/</loc>"));
    }

    #[test]
    fn robots_allows_crawling_and_references_the_sitemap() {
        assert_eq!(
            robots("https://luisfontecilla.cl"),
            "User-agent: *\nAllow: /\n\nSitemap: https://luisfontecilla.cl/sitemap.xml\n"
        );
    }
}
