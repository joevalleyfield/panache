//! A list that opens inside a block quote on the marker line of a list item
//! (`- > - > q`, `- > 1. > q`) keeps its text. The tree used to stop after the
//! inner quote's marker and drop the rest of the line, so it no longer printed
//! the source back.

use panache_parser::syntax::SyntaxKind;
use panache_parser::{Flavor, ParserOptions, parse};

const FLAVORS: [Flavor; 3] = [Flavor::CommonMark, Flavor::Gfm, Flavor::Pandoc];

/// Parse under each flavor, check the tree prints the input back, and return
/// the number of block quotes, lists and paragraphs in it, per flavor.
fn counts(input: &str) -> Vec<(usize, usize, usize)> {
    FLAVORS
        .iter()
        .map(|&flavor| {
            let tree = parse(input, Some(ParserOptions::for_flavor(flavor)));
            assert_eq!(tree.text().to_string(), input, "{flavor:?} prints back");
            let count = |kind| tree.descendants().filter(|n| n.kind() == kind).count();
            (
                count(SyntaxKind::BLOCK_QUOTE),
                count(SyntaxKind::LIST),
                count(SyntaxKind::PARAGRAPH),
            )
        })
        .collect()
}

#[test]
fn a_list_in_a_quote_on_a_marker_line_keeps_its_text() {
    for input in [
        "- > - > quoted text\n",
        "- > - > quoted text\n\nafter\n",
        "- > - > quoted text\n\nafter\n\n\n\n\n\n\n\n\n\n\n\n",
        "- > 1. > q\n",
        "1. > - > q\n",
        "1. > 1. > q\n",
        "* > - > q\n",
        "  - > - > q\n",
    ] {
        for c in counts(input) {
            assert_eq!(c.0, 2, "two quotes in {input:?}");
            assert_eq!(c.1, 2, "two lists in {input:?}");
            assert!(c.2 >= 1, "the inner quote holds a paragraph in {input:?}");
        }
    }
}

#[test]
fn the_text_after_such_a_line_stays_a_separate_paragraph() {
    let input = "- > - > quoted text\n\nafter\n";
    for c in counts(input) {
        assert_eq!(c, (2, 2, 2), "{input:?}");
    }
}

#[test]
fn a_quote_continued_on_the_next_line_stays_one_quote() {
    let input = "- > - > p\n  > > q\n";
    for c in counts(input) {
        assert_eq!(c.1, 2, "{input:?}");
    }
}

#[test]
fn other_shapes_on_such_a_line_print_back() {
    for input in [
        "- > - > # h\n",
        "- > - > <div>\n\nafter\n",
        "- > - > > q\n",
        "- > - > - x\n",
        "- > - > 1. x\n",
        "- > 1. > ```\n  > > code\n",
        "- > - > p\n  > > q\n",
        "> - > - > q\n>\n> after\n",
        "- - > - > q\n",
        "- > - > - > q\n",
        "- > 1. >     q\n",
    ] {
        counts(input);
    }
}
