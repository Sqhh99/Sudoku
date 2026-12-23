//! The XML that Java's `XMLEncoder` writes: objects with only the properties
//! that differ from a new object of the class, and arrays with only the
//! elements that do.

use roxmltree::Node;

/// The elements inside a property of an object.
pub fn property<'a, 'i>(object: Node<'a, 'i>, name: &str) -> Option<Node<'a, 'i>> {
    object
        .children()
        .find(|n| n.has_tag_name("void") && n.attribute("property") == Some(name))
}

/// The changed elements of an array, with their indices.
pub fn elements<'a, 'i>(array: Node<'a, 'i>) -> impl Iterator<Item = (usize, Node<'a, 'i>)> {
    array
        .children()
        .filter_map(|n| Some((n.attribute("index")?.parse().ok()?, n)))
}

/// The number written in a property or an array element.
pub fn number(node: Node) -> Option<i64> {
    let value = node.children().find(Node::is_element)?;
    value.text()?.trim().parse().ok()
}

pub fn number_property(object: Node, name: &str) -> Option<i64> {
    number(property(object, name)?)
}

/// A boolean property that is only written if it is not `default`.
pub fn changed_flag_property(object: Node, name: &str, default: bool) -> bool {
    property(object, name).map_or(default, |p| changed_flag(p, default))
}

/// The boolean written in a property or an array element because it is not
/// `default`. The value may be a reference to any other object with the same
/// value, which is not worth following.
pub fn changed_flag(node: Node, default: bool) -> bool {
    let literal = node.children().find(|n| n.has_tag_name("boolean"));
    match literal.and_then(|n| n.text()) {
        Some(text) => text.trim() == "true",
        None => !default,
    }
}
