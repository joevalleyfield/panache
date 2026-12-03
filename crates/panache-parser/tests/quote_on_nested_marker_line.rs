//! A block quote that opens on the marker line of an item whose own content
//! starts with another list marker (`- - > q`, `1. - > q`) keeps its text. The
//! tree used to stop after the quote's marker and drop the rest of the line,
//! so it no longer printed the source back.

use panache_parser::syntax::SyntaxKind;
use panache_parser::{Flavor, ParserOptions, parse};

const FLAVORS: [Flavor; 3] = [Flavor::CommonMark, Flavor::Gfm, Flavor::Pandoc];

/// Parse under each flavor, check the tree prints the input back, and return
/// the number of block quotes and paragraphs in it, per flavor.
fn quotes_and_paragraphs(input: &str) -> Vec<(usize, usize)> {
    FLAVORS
        .iter()
        .map(|&flavor| {
            let tree = parse(input, Some(ParserOptions::for_flavor(flavor)));
            assert_eq!(tree.text().to_string(), input, "{flavor:?} prints back");
            let count = |kind| tree.descendants().filter(|n| n.kind() == kind).count();
            (count(SyntaxKind::BLOCK_QUOTE), count(SyntaxKind::PARAGRAPH))
        })
        .collect()
}

#[test]
fn a_quote_on_the_marker_line_of_a_two_deep_list_keeps_its_text() {
    for input in [
        "- - > quoted text\n",
        "- - > quoted text\n\nafter\n",
        "- - > quoted text\n\nafter\n\n\n\n\n\n\n\n\n\n\n\n",
        "* - > q\n",
        "1. - > q\n",
        "- 1. > q\n",
        "- - - > q\n",
    ] {
        for counts in quotes_and_paragraphs(input) {
            assert_eq!(counts.0, 1, "one quote in {input:?}");
            assert!(counts.1 >= 1, "the quote holds a paragraph in {input:?}");
        }
    }
}

#[test]
fn the_text_after_the_quote_stays_a_separate_paragraph() {
    let input = "- - > quoted text\n\nafter\n";
    for counts in quotes_and_paragraphs(input) {
        assert_eq!(counts, (1, 2), "{input:?}");
    }
}

#[test]
fn a_quote_continued_on_the_next_line_stays_one_quote() {
    let input = "- - > p\n    > q\n";
    for counts in quotes_and_paragraphs(input) {
        assert_eq!(counts, (1, 1), "{input:?}");
    }
}

#[test]
fn other_shapes_on_such_a_line_print_back() {
    for input in [
        "- - > # h\n",
        "- - > <div>\n\nafter\n",
        "- - > > q\n",
        "- - > - x\n",
        "- - > 1. x\n",
        "> - - > q\n>\n> after\n",
        "- - > p\n  > q\n",
    ] {
        quotes_and_paragraphs(input);
    }
}
