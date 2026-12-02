//! A tab ahead of a quote marker that sits at a list item's content column must
//! come back out as the tab, not as the four spaces it spans, in every flavor
//! and wherever the marker lands: straight into the tree, or held in a list
//! item's, a paragraph's or a definition's buffer first.

use panache_parser::{Flavor, ParserOptions, parse};

const FLAVORS: [Flavor; 3] = [Flavor::CommonMark, Flavor::Gfm, Flavor::Pandoc];

fn assert_prints_back(input: &str) {
    for flavor in FLAVORS {
        let tree = parse(input, Some(ParserOptions::for_flavor(flavor)));
        assert_eq!(
            tree.text().to_string(),
            input,
            "{flavor:?} does not print back {input:?}"
        );
    }
}

#[test]
fn tab_before_a_marker_after_a_quoted_list_item() {
    assert_prints_back(">- x\n\t>");
    assert_prints_back(">- x\n\t>\n");
    assert_prints_back(">- x\n \t>");
}

#[test]
fn tab_before_a_marker_after_a_quoted_fence() {
    assert_prints_back(">- ```\n```\n\t>");
}

#[test]
fn tab_before_a_marker_with_text_after_an_unclosed_fence() {
    assert_prints_back("> - ```\n\t> x");
}

#[test]
fn tab_before_a_marker_with_text_after_a_list_item() {
    assert_prints_back(">- x\n\t> y");
}

#[test]
fn tab_before_a_marker_in_a_paragraph_and_a_definition() {
    assert_prints_back("1. > x\n\t> y\n");
    assert_prints_back("Term\n: def\n\t> y\n");
}
