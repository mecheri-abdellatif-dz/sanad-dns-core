//! Parser for the DNS-relevant subset of AdGuard filter syntax.

use serde::{Deserialize, Serialize};

use crate::{FilterAction, FilterParser, FilterRule, ParserError, RuleType};

/// Canonicalizes a DNS name using UTS #46/IDNA and DNS wire-length limits.
pub fn normalize_domain(domain: &str) -> Result<String, ParserError> {
    let input = domain.trim().trim_end_matches('.');
    if input.is_empty() {
        return Err(ParserError::InvalidSyntax("empty domain name".into()));
    }

    let ascii = idna::domain_to_ascii(input)
        .map_err(|_| ParserError::InvalidSyntax(format!("invalid domain name: {domain}")))?
        .to_ascii_lowercase();

    if ascii.len() > 253
        || ascii.split('.').any(|label| {
            label.is_empty()
                || label.len() > 63
                || label.bytes().any(|b| b.is_ascii_whitespace() || b == b'/')
        })
    {
        return Err(ParserError::InvalidSyntax(format!(
            "invalid DNS name or label length: {domain}"
        )));
    }
    Ok(ascii)
}

#[derive(Debug, Default, Clone, Copy)]
pub struct AdGuardParser;

/// Options which affect rule selection. Browser-only modifiers are retained so
/// imported lists can be processed without losing their meaning.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RuleOptions {
    #[serde(default)]
    pub important: bool,
    #[serde(default)]
    pub match_case: bool,
    #[serde(default)]
    pub third_party: bool,
    #[serde(default)]
    pub not_third_party: bool,
    #[serde(default)]
    pub domains: Vec<String>,
    #[serde(default)]
    pub excluded_domains: Vec<String>,
    #[serde(default)]
    pub clients: Vec<String>,
    #[serde(default)]
    pub denied_domains: Vec<String>,
    #[serde(default)]
    pub dns_types: Vec<String>,
    #[serde(default)]
    pub dns_rewrite: Option<String>,
    #[serde(default)]
    pub badfilter: bool,
    #[serde(default)]
    pub unsupported: Vec<String>,
}

impl FilterParser for AdGuardParser {
    fn parse(&self, line: &str) -> Result<FilterRule, ParserError> {
        let line = line.trim();
        if line.is_empty()
            || line.starts_with('!')
            || (line.starts_with('#') && !line.contains("##") && !line.contains("#@#"))
        {
            return Err(ParserError::InvalidSyntax("comment or empty line".into()));
        }

        let (body, is_exception) = line
            .strip_prefix("@@")
            .map_or((line, false), |body| (body, true));
        if body.is_empty() {
            return Err(ParserError::InvalidSyntax("empty exception rule".into()));
        }

        let mut rule = self.parse_inner(body)?;
        rule.is_exception = is_exception || rule.is_exception;
        rule.action = if rule.is_exception {
            FilterAction::Allow
        } else {
            FilterAction::Block
        };
        Ok(rule)
    }
}

impl AdGuardParser {
    fn parse_inner(&self, line: &str) -> Result<FilterRule, ParserError> {
        let (body, options) = split_options(line)?;
        let body = body.trim();
        if body.is_empty() {
            return Err(ParserError::InvalidSyntax("missing rule body".into()));
        }

        if let Some(selector) = body.strip_prefix("#@#") {
            return Ok(rule(RuleType::Cosmetic, selector, options, true));
        }
        if let Some(selector) = body.strip_prefix("##") {
            return Ok(rule(RuleType::Cosmetic, selector, options, false));
        }

        if body.starts_with('/') && body.ends_with('/') && body.len() > 2 {
            let pattern = &body[1..body.len() - 1];
            regex::Regex::new(pattern)?;
            return Ok(rule(RuleType::Regex, pattern, options, false));
        }

        if let Some(hosts_rule) = parse_hosts(body, &options)? {
            return Ok(hosts_rule);
        }

        if let Some(domain) = body.strip_prefix("||") {
            let pattern = domain.strip_suffix('^').unwrap_or(domain);
            if pattern.contains('*') || pattern.contains('?') {
                if pattern.is_empty() {
                    return Err(ParserError::InvalidSyntax("empty wildcard".into()));
                }
                return Ok(rule(
                    RuleType::Wildcard,
                    &pattern.to_ascii_lowercase(),
                    options,
                    false,
                ));
            }
            return Ok(rule(
                RuleType::Domain,
                &normalize_domain(pattern)?,
                options,
                false,
            ));
        }

        if body.starts_with('|') || body.contains("://") || body.contains('/') {
            return Ok(rule(RuleType::Url, body.trim_matches('|'), options, false));
        }

        if body.contains('*') || body.contains('?') {
            return Ok(rule(
                RuleType::Wildcard,
                &body.to_ascii_lowercase(),
                options,
                false,
            ));
        }

        Ok(rule(
            RuleType::Domain,
            &normalize_domain(body)?,
            options,
            false,
        ))
    }
}

fn rule(
    rule_type: RuleType,
    pattern: &str,
    options: RuleOptions,
    is_exception: bool,
) -> FilterRule {
    FilterRule {
        rule_type,
        pattern: pattern.trim().to_string(),
        action: if is_exception {
            FilterAction::Allow
        } else {
            FilterAction::Block
        },
        is_exception,
        options,
    }
}

fn parse_hosts(body: &str, options: &RuleOptions) -> Result<Option<FilterRule>, ParserError> {
    let mut fields = body.split_whitespace();
    let Some(address) = fields.next() else {
        return Ok(None);
    };
    if address.parse::<std::net::IpAddr>().is_err() {
        return Ok(None);
    }

    let hostname = fields
        .next()
        .ok_or_else(|| ParserError::InvalidSyntax("hosts rule has no hostname".into()))?;
    if fields.next().is_some() {
        return Err(ParserError::UnsupportedType(
            "multiple hostnames per line are not supported; split them into separate rules".into(),
        ));
    }
    Ok(Some(rule(
        RuleType::Hosts,
        &normalize_domain(hostname)?,
        options.clone(),
        false,
    )))
}

fn split_options(line: &str) -> Result<(&str, RuleOptions), ParserError> {
    let regex_end = line.starts_with('/').then(|| line.rfind('/')).flatten();
    let separator = line.char_indices().rev().find_map(|(index, ch)| {
        (ch == '$'
            && regex_end.is_none_or(|end| index > end)
            && (index == 0 || line.as_bytes()[index - 1] != b'\\'))
            .then_some(index)
    });
    let Some(index) = separator else {
        return Ok((line, RuleOptions::default()));
    };
    Ok((&line[..index], parse_options(&line[index + 1..])))
}

fn parse_options(input: &str) -> RuleOptions {
    let mut options = RuleOptions::default();
    for raw in input.split(',').map(str::trim).filter(|v| !v.is_empty()) {
        let (name, value) = raw.split_once('=').map_or((raw, ""), |(k, v)| (k, v));
        let values = || {
            value
                .split('|')
                .filter(|v| !v.is_empty())
                .map(str::to_string)
                .collect::<Vec<_>>()
        };
        match name {
            "important" => options.important = true,
            "match-case" => options.match_case = true,
            "third-party" => options.third_party = true,
            "~third-party" => options.not_third_party = true,
            "domain" => options.domains = values(),
            "~domain" => options.excluded_domains = values(),
            "client" => options.clients = values(),
            "denyallow" => options.denied_domains = values(),
            "dnstype" => options.dns_types = values(),
            "dnsrewrite" => options.dns_rewrite = Some(value.to_string()),
            "badfilter" => options.badfilter = true,
            other => options.unsupported.push(other.to_string()),
        }
    }
    options
}

#[cfg(test)]
mod tests {
    use super::*;

    const PARSER: AdGuardParser = AdGuardParser;

    #[test]
    fn parses_and_canonicalizes_domain_rules() {
        let rule = PARSER.parse("||ExAmple.COM^$important").unwrap();
        assert_eq!(rule.rule_type, RuleType::Domain);
        assert_eq!(rule.pattern, "example.com");
        assert!(rule.options.important);
        assert!(!rule.is_exception);
    }

    #[test]
    fn parses_exceptions_hosts_wildcards_and_regex() {
        assert!(PARSER.parse("@@||example.com^").unwrap().allows());
        assert_eq!(
            PARSER.parse("0.0.0.0 Example.COM.").unwrap().rule_type,
            RuleType::Hosts
        );
        assert_eq!(
            PARSER.parse("||*.example.com^").unwrap().rule_type,
            RuleType::Wildcard
        );
        assert_eq!(
            PARSER
                .parse("/ads[0-9]+\\.example\\.com/")
                .unwrap()
                .rule_type,
            RuleType::Regex
        );
    }

    #[test]
    fn normalizes_idna_and_rejects_invalid_names() {
        assert_eq!(
            normalize_domain("BÜCHER.Example.").unwrap(),
            "xn--bcher-kva.example"
        );
        assert!(PARSER.parse("||bad..example^").is_err());
        assert!(PARSER.parse("||has space.example^").is_err());
    }

    #[test]
    fn list_parser_skips_comments_and_empty_lines() {
        assert_eq!(PARSER.parse_line(" ! comment").unwrap(), None);
        assert_eq!(PARSER.parse_line("# comment").unwrap(), None);
        assert!(PARSER.parse_line("||example.com^").unwrap().is_some());
    }

    #[test]
    fn parses_dns_modifiers() {
        let rule = PARSER
            .parse("||example.com^$client=child|tablet,dnstype=A|AAAA,denyallow=good.com")
            .unwrap();
        assert_eq!(rule.options.clients, ["child", "tablet"]);
        assert_eq!(rule.options.dns_types, ["A", "AAAA"]);
        assert_eq!(rule.options.denied_domains, ["good.com"]);
    }

    #[test]
    fn rules_are_serializable() {
        let rule = PARSER.parse("||example.com^").unwrap();
        let json = serde_json::to_string(&rule).unwrap();
        assert_eq!(serde_json::from_str::<FilterRule>(&json).unwrap(), rule);
    }
}
