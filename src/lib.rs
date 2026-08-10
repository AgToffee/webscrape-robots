//! robots.txt parser with allow/disallow matching.
use anyhow::Result;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct RobotsTxt { rules: Vec<Rule>, sitemaps: Vec<String>, crawl_delay: Option<u64> }
#[derive(Debug, Clone)]
struct Rule { path: String, allow: bool }

impl RobotsTxt {
    pub fn parse(content: &str) -> Self {
        let mut rules = Vec::new();
        let mut sitemaps = Vec::new();
        let mut crawl_delay = None;
        let mut in_user_agent = false;
        for line in content.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() { continue; }
            let (key, val) = match line.find(':') { Some(i) => (line[..i].trim().to_lowercase(), line[i+1..].trim().to_string()), None => continue };
            match key.as_str() {
                "user-agent" => { in_user_agent = true; }
                "disallow" if in_user_agent && !val.is_empty() => { rules.push(Rule { path: val, allow: false }); }
                "allow" if in_user_agent && !val.is_empty() => { rules.push(Rule { path: val, allow: true }); }
                "sitemap" => { sitemaps.push(val); }
                "crawl-delay" if in_user_agent => { crawl_delay = val.parse().ok(); }
                _ => {}
            }
        }
        Self { rules, sitemaps, crawl_delay }
    }

    pub fn is_allowed(&self, path: &str) -> bool {
        for rule in &self.rules {
            if path.starts_with(&rule.path) { return rule.allow; }
        }
        true
    }

    pub fn crawl_delay(&self) -> Option<u64> { self.crawl_delay }
    pub fn sitemaps(&self) -> &[String] { &self.sitemaps }

    pub async fn fetch(client: &reqwest::Client, base_url: &str) -> Result<Self> {
        let url = format!("{}/robots.txt", base_url.trim_end_matches('/'));
        let resp = client.get(&url).send().await?;
        let content = resp.text().await.unwrap_or_default();
        Ok(Self::parse(&content))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_parse() {
        let r = RobotsTxt::parse("User-agent: *\nDisallow: /admin\nAllow: /admin/login\nCrawl-delay: 5");
        assert!(!r.is_allowed("/admin/dashboard"));
        assert!(r.is_allowed("/admin/login"));
        assert!(r.is_allowed("/public"));
        assert_eq!(r.crawl_delay(), Some(5));
    }
}
