//! An HTML block inside a quote stays one block when the list indentation
//! before the quote marker is four columns or more: an ordered marker such as
//! `10.`, or a list inside a list. CommonMark and GFM both read the whole
//! comment, tag or `<pre>` as one block.

use panache_parser::syntax::SyntaxKind;
use panache_parser::{Flavor, ParserOptions, parse};

const FLAVORS: [Flavor; 2] = [Flavor::CommonMark, Flavor::Gfm];

/// Parse under each flavor, check the tree prints the input back, and return
/// the number of HTML blocks and paragraphs in it.
fn html_blocks_and_paragraphs(input: &str) -> Vec<(usize, usize)> {
    FLAVORS
        .iter()
        .map(|&flavor| {
            let tree = parse(input, Some(ParserOptions::for_flavor(flavor)));
            assert_eq!(tree.text().to_string(), input, "{flavor:?} prints back");
            let count = |kind| tree.descendants().filter(|n| n.kind() == kind).count();
            (count(SyntaxKind::HTML_BLOCK), count(SyntaxKind::PARAGRAPH))
        })
        .collect()
}

fn assert_one_html_block(input: &str) {
    for counts in html_blocks_and_paragraphs(input) {
        assert_eq!(
            counts,
            (1, 0),
            "one HTML block and no paragraph in {input:?}"
        );
    }
}

#[test]
fn a_comment_in_a_quote_in_a_ten_item() {
    assert_one_html_block("10. > <!-- x\n    > delta\n    >      alpha\n    > -->\n");
    assert_one_html_block("10. x\n\n    > <!-- x\n    > delta\n    > -->\n");
    assert_one_html_block("10) x\n\n    > <!-- x\n    > delta\n    > -->\n");
}

#[test]
fn a_comment_in_a_quote_two_lists_deep() {
    assert_one_html_block("- a\n\n  - b\n\n    > <!-- x\n    > delta\n    > -->\n");
    assert_one_html_block("1. a\n\n   1. b\n\n      > <!-- x\n      > delta\n      > -->\n");
}

#[test]
fn a_pre_block_in_a_quote_two_lists_deep() {
    assert_one_html_block("- a\n\n  - b\n\n    > <pre>\n    >   x\n    > </pre>\n");
}

#[test]
fn a_blank_quoted_line_ends_a_type_6_block() {
    // A type 6 block ends at a blank quoted line; what follows is a paragraph.
    let input = "- a\n\n  - b\n\n    > <div>\n    > x\n    >\n    > y\n";
    for counts in html_blocks_and_paragraphs(input) {
        assert_eq!(counts, (1, 1), "{input:?}");
    }
}

#[test]
fn a_line_short_of_the_quote_ends_the_block() {
    // The last line carries no marker, so it isn't part of the quote; as raw
    // HTML cannot be continued lazily it opens a paragraph in the inner item.
    let input = "- a\n\n  - b\n\n    > <!-- x\n    > y\n    z\n";
    for counts in html_blocks_and_paragraphs(input) {
        assert_eq!(counts.0, 1, "{input:?}");
    }
}
