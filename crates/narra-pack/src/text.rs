//! Text documents. See section 4 of the specification.

use std::collections::BTreeSet;

use roxmltree::{Document, Node};

const DOCTYPE: &str = "<!DOCTYPE html>";
const BLOCK_PARENTS: &[&str] = &["body", "section", "blockquote"];
const INLINE_PARENTS: &[&str] = &[
    "h1", "h2", "h3", "p", "span", "em", "strong", "i", "b", "ruby", "rt",
];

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

/// Checks a text document and returns its ids, or the first problem found.
///
/// Players insert this markup into a page, so whatever is not known to be safe, or
/// might read differently to an HTML parser, is an error.
pub(crate) fn ids(html: &str) -> Result<BTreeSet<String>, String> {
    let xml = html
        .strip_prefix(DOCTYPE)
        .ok_or_else(|| format!("must start with {DOCTYPE}"))?;
    // An HTML parser may end these early, and then see markup that XML does not.
    for markup in ["<!--", "<![CDATA[", "<?"] {
        if xml.contains(markup) {
            return Err(format!("{markup:?} is not allowed"));
        }
    }
    let document = Document::parse(xml).map_err(|e| e.to_string())?;

    let mut ids = BTreeSet::new();
    for node in document.descendants() {
        let at = |message: String| {
            let position = document.text_pos_at(node.range().start);
            format!("line {}: {message}", position.row)
        };
        let parent = node.parent_element().map(|parent| parent.tag_name().name());
        if node.is_text() && matches!(parent, Some("html" | "head")) {
            // An HTML parser would move it into the body.
            if node
                .text()
                .is_some_and(|text| !text.trim_ascii().is_empty())
            {
                return Err(at("text is not allowed outside <body>".into()));
            }
        }
        if node.is_element() {
            check_element(node, parent, xml).map_err(at)?;
            if let Some(id) = node.attribute("id")
                && !ids.insert(id.to_owned())
            {
                return Err(at(format!("another element already has the id {id:?}")));
            }
        }
    }
    let root = document.root_element().children().filter(Node::is_element);
    if !root.map(|node| node.tag_name().name()).eq(["head", "body"]) {
        return Err("<html> must contain one <head> and then one <body>".into());
    }
    Ok(ids)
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
