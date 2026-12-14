//! HTML comparison: normalization plus golden-vs-actual diffs.
//!
//! Normalization makes rendered HTML fragments stable across cosmetic
//! differences that do not indicate a rendering bug: attribute order, style
//! declaration order and spacing, and text node whitespace. The normalized
//! form is a one-tag-per-line tree, so diffs show exactly which control
//! (tag + attributes) diverged.

use std::collections::BTreeMap;

/// Void (child-less) elements the renderers emit without a closing tag.
const VOID_ELEMENTS: &[&str] = &[
    "input", "img", "br", "hr", "area", "base", "col", "embed", "link", "meta", "param", "source",
    "track", "wbr",
];

/// A single mismatching normalized line.
#[derive(Debug, Clone)]
pub struct Diff {
    /// 1-based line number in the normalized output.
    pub line: usize,
    pub expected: String,
    pub actual: String,
}

/// Normalize a rendered HTML fragment: parse, sort attributes and style
/// declarations, collapse whitespace, and emit one tag per line (children
/// indented by two spaces).
pub fn normalize(html: &str) -> Vec<String> {
    let nodes = parse_fragment(html);
    let mut lines = Vec::new();
    for node in &nodes {
        emit_node(node, 0, &mut lines);
    }
    lines
}

pub(crate) enum Node {
    Element {
        name: String,
        attrs: Vec<(String, String)>,
        children: Vec<Node>,
    },
    Text(String),
}

/// Minimal HTML fragment tokenizer. The fragments come from the layout
/// renderers, so they are well-formed: quoted attribute values, no comments,
/// no script content.
pub(crate) fn parse_fragment(html: &str) -> Vec<Node> {
    let mut stack: Vec<Node> = vec![Node::Element {
        name: String::new(),
        attrs: Vec::new(),
        children: Vec::new(),
    }];
    let mut index = 0;
    while index < html.len() {
        let rest = &html[index..];
        if !rest.starts_with('<') {
            // Skip the whole first character: it may be multibyte (the
            // fragments carry Unicode captions).
            let first_len = rest.chars().next().map_or(0, |c| c.len_utf8());
            let next = rest[first_len..]
                .find('<')
                .map_or(rest.len(), |p| p + first_len);
            stack.last_mut().unwrap().push_text(&rest[..next]);
            index += next;
            continue;
        }
        // Scan the tag to its unquoted '>'.
        let mut cursor = index + 1;
        let mut in_quote = None;
        while cursor < html.len() {
            let c = html[cursor..].chars().next().unwrap();
            match in_quote {
                Some(quote) if c == quote => in_quote = None,
                None if c == '"' || c == '\'' => in_quote = Some(c),
                None if c == '>' => break,
                _ => {}
            }
            cursor += c.len_utf8();
        }
        let tag_body = &html[index + 1..cursor.min(html.len())];
        if tag_body.starts_with('/') {
            // Close tag: pop the open element onto its parent.
            let node = stack.pop().expect("unbalanced tag in rendered fragment");
            stack.last_mut().expect("root lost").push_child(node);
        } else {
            let tag = tag_body.trim_end_matches('/');
            let node = parse_element(tag);
            let void = match &node {
                Node::Element { name, .. } => VOID_ELEMENTS.contains(&name.as_str()),
                Node::Text(_) => false,
            };
            if tag_body.ends_with('/') || void {
                stack.last_mut().expect("root lost").push_child(node);
            } else {
                stack.push(node);
            }
        }
        index = (cursor + 1).min(html.len());
    }
    let root = stack.pop().expect("unbalanced tags");
    match root {
        Node::Element { children, .. } => children,
        Node::Text(_) => Vec::new(),
    }
}

impl Node {
    fn push_child(&mut self, child: Node) {
        if let Node::Element { children, .. } = self {
            children.push(child);
        }
    }

    /// Push a text run, collapsed like a browser would render it.
    fn push_text(&mut self, text: &str) {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return;
        }
        let collapsed = trimmed.split_whitespace().collect::<Vec<_>>().join(" ");
        self.push_child(Node::Text(collapsed));
    }
}

fn parse_element(tag: &str) -> Node {
    let name: String = tag.chars().take_while(|c| !c.is_whitespace()).collect();
    let rest = &tag[name.len()..];
    let mut attrs = Vec::new();
    let mut chars = rest.chars().peekable();
    loop {
        // Skip whitespace.
        while chars.peek().is_some_and(|c| c.is_whitespace()) {
            chars.next();
        }
        let Some(&start) = chars.peek() else { break };
        if start == '/' {
            chars.next();
            continue;
        }
        let _ = start;
        // Attribute name up to '=' or whitespace.
        let mut name = String::new();
        while let Some(&c) = chars.peek() {
            if c == '=' || c.is_whitespace() {
                break;
            }
            name.push(c);
            chars.next();
        }
        if name.is_empty() {
            break;
        }
        while chars.peek().is_some_and(|c| c.is_whitespace()) {
            chars.next();
        }
        let mut value = String::new();
        if chars.peek() == Some(&'=') {
            chars.next();
            while chars.peek().is_some_and(|c| c.is_whitespace()) {
                chars.next();
            }
            if let Some(&quote) = chars.peek().filter(|c| **c == '"' || **c == '\'') {
                chars.next();
                for c in chars.by_ref() {
                    if c == quote {
                        break;
                    }
                    value.push(c);
                }
            } else {
                while let Some(&c) = chars.peek() {
                    if c.is_whitespace() {
                        break;
                    }
                    value.push(c);
                    chars.next();
                }
            }
        }
        attrs.push((name, value));
    }
    Node::Element {
        name,
        attrs,
        children: Vec::new(),
    }
}

fn emit_node(node: &Node, depth: usize, out: &mut Vec<String>) {
    let pad = " ".repeat(depth);
    match node {
        Node::Text(text) => out.push(format!("{pad}{text}")),
        Node::Element {
            name,
            attrs,
            children,
        } => {
            let mut sorted: Vec<(String, String)> = attrs
                .iter()
                .map(|(key, value)| {
                    let value = if key == "style" {
                        normalize_style(value)
                    } else {
                        value.clone()
                    };
                    (key.clone(), value)
                })
                .collect();
            sorted.sort();
            let rendered: Vec<String> = sorted
                .iter()
                .map(|(key, value)| format!("{key}=\"{value}\""))
                .collect();
            let inner = rendered.join(" ");
            if inner.is_empty() {
                out.push(format!("{pad}<{name}>"));
            } else {
                out.push(format!("{pad}<{name} {inner}>"));
            }
            for child in children {
                emit_node(child, depth + 2, out);
            }
        }
    }
}

/// Parse a style attribute into canonical `name -> value` declarations
/// (lower-cased property names, whitespace collapsed values).
pub(crate) fn style_map(style: &str) -> BTreeMap<String, String> {
    style
        .split(';')
        .map(|decl| {
            let mut parts = decl.splitn(2, ':');
            let name = parts.next().unwrap_or("").trim().to_lowercase();
            let value = parts.next().unwrap_or("").trim();
            let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
            (name, value)
        })
        .filter(|(name, _)| !name.is_empty())
        .collect()
}

/// Normalize a style attribute: sorted declarations, canonical spacing.
fn normalize_style(style: &str) -> String {
    style_map(style)
        .into_iter()
        .map(|(name, value)| format!("{name}:{value}"))
        .collect::<Vec<_>>()
        .join(";")
}

/// Compare golden-normalized lines against actual-normalized lines.
pub fn compare(expected: &[String], actual: &[String]) -> Vec<Diff> {
    let count = expected.len().max(actual.len());
    let mut diffs = Vec::new();
    for index in 0..count {
        let e = expected.get(index).map(String::as_str).unwrap_or("");
        let a = actual.get(index).map(String::as_str).unwrap_or("");
        if e != a {
            diffs.push(Diff {
                line: index + 1,
                expected: e.to_string(),
                actual: a.to_string(),
            });
        }
    }
    diffs
}

/// First index where `a` and `b` differ, if any.
pub fn first_mismatch(a: &[String], b: &[String]) -> Option<usize> {
    a.iter()
        .zip(b)
        .position(|(x, y)| x != y)
        .or(if a.len() != b.len() {
            Some(a.len().min(b.len()))
        } else {
            None
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_attribute_and_style_order() {
        let a =
            normalize(r#"<div class="vb6-label" style="color: red; width:  20px">Hi  all</div>"#);
        let b = normalize(r#"<div style="width:20px;color:red" class="vb6-label">Hi  all</div>"#);
        assert_eq!(a, b);
        assert_eq!(a.len(), 2);
        assert_eq!(
            a[0],
            r#"<div class="vb6-label" style="color:red;width:20px">"#
        );
        assert_eq!(a[1], "  Hi all");
    }

    #[test]
    fn nests_children_under_parents() {
        let lines = normalize(
            r#"<fieldset><legend>Panel</legend><div class="vb6-label">x</div></fieldset>"#,
        );
        assert_eq!(lines[0], "<fieldset>");
        assert_eq!(lines[1], "  <legend>");
        assert_eq!(lines[2], "    Panel");
        assert_eq!(lines[3], r#"  <div class="vb6-label">"#);
        assert_eq!(lines[4], "    x");
        assert_eq!(lines.len(), 5);
    }

    #[test]
    fn handles_adjacent_void_elements() {
        let lines = normalize(r#"<input type="text" id="Text1"><input type="checkbox">"#);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], r#"<input id="Text1" type="text">"#);
    }

    #[test]
    fn detects_divergence_at_control_level() {
        let a = normalize(r#"<div class="vb6-label" style="color:red">Hi</div>"#);
        let b = normalize(r#"<div class="vb6-label" style="color:blue">Hi</div>"#);
        let diffs = compare(&a, &b);
        assert_eq!(diffs.len(), 1);
        assert_eq!(diffs[0].line, 1);
        assert_eq!(first_mismatch(&a, &b), Some(0));
        assert_eq!(first_mismatch(&a, &a), None);
    }
}
