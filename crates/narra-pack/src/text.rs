//! Text documents. See section 4 of the specification.

use std::collections::BTreeMap;

use roxmltree::{Document, Node};

const DOCTYPE: &str = "<!DOCTYPE html>";
const BLOCK_PARENTS: &[&str] = &["body", "section", "blockquote"];
const INLINE_PARENTS: &[&str] = &[
    "h1", "h2", "h3", "p", "span", "em", "strong", "i", "b", "ruby", "rt",
];

/// Most attributes in one tag before the document is refused unparsed. No element may
/// have more than five; the slack keeps the clearer message for ordinary mistakes.
const MAX_ATTRIBUTES: usize = 64;

/// Properties of an element with an `id`, used to check story references.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Target {
    /// Whether the element is a descendant of `<body>`.
    pub in_body: bool,
    /// Whether the element or an ancestor has a `hidden` attribute.
    pub hidden: bool,
    /// Whether the element contains text other than Unicode `White_Space`, outside
    /// any `hidden` descendant of itself.
    pub has_text: bool,
}

/// The elements that may contain `element`, or `None` if it is not allowed at all.
fn parents(element: &str) -> Option<&'static [&'static str]> {
    Some(match element {
        "html" => &[],
        "head" | "body" => &["html"],
        "meta" | "title" => &["head"],
        "section" | "h1" | "h2" | "h3" | "p" | "blockquote" | "hr" => BLOCK_PARENTS,
        "br" | "span" | "em" | "strong" | "i" | "b" | "ruby" => INLINE_PARENTS,
        "rt" | "rp" => &["ruby"],
        _ => return None,
    })
}

fn is_void(element: &str) -> bool {
    matches!(element, "meta" | "br" | "hr")
}

/// Refuses tags whose cost to the XML parser is not proportional to their size.
///
/// The parser compares each attribute with the others in its tag, and copies every
/// namespace in scope for each element that declares one. A small document could
/// otherwise take minutes or gigabytes before [`check_element`] sees it.
fn check_tags(xml: &str) -> Result<(), String> {
    let mut rest = xml;
    while let Some(start) = rest.find('<') {
        rest = &rest[start + 1..];
        let mut attributes = 0;
        // A `>` inside quotes does not end the tag. The parser reports unclosed tags.
        while let Some(end) = rest.find(['>', '"', '\'']) {
            let error = |message: String| {
                let line = xml[..xml.len() - rest.len()].matches('\n').count() + 1;
                Err(format!("line {line}: {message}"))
            };
            if rest[..end].contains("xmlns") {
                return error("namespaces are not allowed".into());
            }
            let (delimiter, after) = rest[end..].split_at(1);
            if delimiter == ">" {
                rest = after;
                break;
            }
            attributes += 1;
            if attributes > MAX_ATTRIBUTES {
                return error(format!("a tag has more than {MAX_ATTRIBUTES} attributes"));
            }
            let Some((_, after)) = after.split_once(delimiter) else {
                return Ok(());
            };
            rest = after;
        }
    }
    Ok(())
}

struct Frame<'a, 'input> {
    node: Node<'a, 'input>,
    in_body: bool,
    hidden: bool,
    has_text: bool,
    next_child: Option<Node<'a, 'input>>,
}

/// Checks a text document and returns its `id` targets, or the first problem found.
///
/// Players insert this markup into a page, so whatever is not known to be safe, or
/// might read differently to an HTML parser, is an error.
pub(crate) fn targets(html: &str) -> Result<BTreeMap<String, Target>, String> {
    let xml = html
        .strip_prefix(DOCTYPE)
        .ok_or_else(|| format!("must start with {DOCTYPE}"))?;
    // An HTML parser may end these early, and then see markup that XML does not.
    for markup in ["<!--", "<![CDATA[", "<?"] {
        if xml.contains(markup) {
            return Err(format!("{markup:?} is not allowed"));
        }
    }
    check_tags(xml)?;
    let document = Document::parse(xml).map_err(|e| e.to_string())?;
    let at = |node: Node<'_, '_>, message: String| {
        let position = document.text_pos_at(node.range().start);
        format!("line {}: {message}", position.row)
    };

    let root = document.root_element();
    check_element(root, None, xml).map_err(|message| at(root, message))?;

    let mut targets = BTreeMap::new();
    let root_hidden = root.has_attribute("hidden");
    if let Some(id) = root.attribute("id") {
        targets.insert(
            id.to_owned(),
            Target {
                in_body: false,
                hidden: root_hidden,
                has_text: false,
            },
        );
    }

    // Walk with an explicit stack so deeply nested input cannot overflow the call stack.
    let mut stack = vec![Frame {
        node: root,
        in_body: false,
        hidden: root_hidden,
        has_text: false,
        next_child: root.first_child(),
    }];

    while let Some(frame) = stack.last_mut() {
        if let Some(child) = frame.next_child {
            frame.next_child = child.next_sibling();
            let parent_name = frame.node.tag_name().name();
            if child.is_text() {
                if matches!(parent_name, "html" | "head") {
                    // An HTML parser would move it into the body.
                    if child
                        .text()
                        .is_some_and(|text| !text.trim_ascii().is_empty())
                    {
                        return Err(at(child, "text is not allowed outside <body>".into()));
                    }
                }
                if child.text().is_some_and(|text| !text.trim().is_empty()) {
                    frame.has_text = true;
                }
            } else if child.is_element() {
                check_element(child, Some(parent_name), xml)
                    .map_err(|message| at(child, message))?;
                let in_body = frame.in_body || parent_name == "body";
                let hidden = frame.hidden || child.has_attribute("hidden");
                if let Some(id) = child.attribute("id")
                    && targets
                        .insert(
                            id.to_owned(),
                            Target {
                                in_body,
                                hidden,
                                has_text: false,
                            },
                        )
                        .is_some()
                {
                    return Err(at(
                        child,
                        format!("another element already has the id {id:?}"),
                    ));
                }
                stack.push(Frame {
                    node: child,
                    in_body,
                    hidden,
                    has_text: false,
                    next_child: child.first_child(),
                });
            }
        } else if let Some(finished) = stack.pop() {
            if let Some(id) = finished.node.attribute("id")
                && let Some(target) = targets.get_mut(id)
            {
                target.has_text = finished.has_text;
            }
            if finished.has_text
                && !finished.node.has_attribute("hidden")
                && let Some(parent) = stack.last_mut()
            {
                parent.has_text = true;
            }
        }
    }

    let root_elements = root.children().filter(Node::is_element);
    if !root_elements
        .map(|node| node.tag_name().name())
        .eq(["head", "body"])
    {
        return Err("<html> must contain one <head> and then one <body>".into());
    }
    Ok(targets)
}

fn check_element(node: Node<'_, '_>, parent: Option<&str>, xml: &str) -> Result<(), String> {
    // Without declarations, the only prefix that parses is the built-in `xml:`.
    if node
        .namespaces()
        .any(|namespace| namespace.name() != Some("xml"))
    {
        return Err("namespaces are not allowed".into());
    }
    let name = node.tag_name().name();
    let allowed = match (parents(name), parent) {
        (None, _) => return Err(format!("<{name}> is not allowed")),
        (Some(parents), Some(parent)) => parents.contains(&parent),
        (Some(_), None) => name == "html",
    };
    if !allowed {
        let parent = parent.unwrap_or("the document");
        return Err(format!("<{name}> is not allowed in {parent}"));
    }

    let self_closed = xml[node.range()].ends_with("/>") && !node.has_children();
    if self_closed != is_void(name) {
        let expected = if is_void(name) {
            "be self-closed"
        } else {
            "have an end tag"
        };
        return Err(format!("<{name}> must {expected}"));
    }

    for attribute in node.attributes() {
        let allowed = match attribute.name() {
            "id" | "lang" | "dir" | "hidden" => attribute.namespace().is_none(),
            "charset" => name == "meta" && attribute.value().eq_ignore_ascii_case("utf-8"),
            _ => false,
        };
        if !allowed {
            let attribute = &xml[attribute.range_qname()];
            return Err(format!(
                "this {attribute:?} attribute is not allowed on <{name}>"
            ));
        }
    }
    Ok(())
}
