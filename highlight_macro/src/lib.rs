use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, LitStr};
use syntect::easy::HighlightLines;
use syntect::highlighting::ThemeSet;
use syntect::html::{styled_line_to_highlighted_html, IncludeBackground};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

/// Highlights a Rust code string literal at compile time using syntect.
///
/// Returns a `&'static str` of HTML with inline `<span style="...">` tags.
/// Use with `inner_html` to render the highlighted code.
///
/// ```ignore
/// const CODE: &str = highlight_rust!(r#"let x = 5;"#);
/// ```
#[proc_macro]
pub fn highlight_rust(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as LitStr);
    let code = input.value();

    let ss = SyntaxSet::load_defaults_newlines();
    let ts = ThemeSet::load_defaults();
    let syntax = ss.find_syntax_by_extension("rs").unwrap();
    let theme = &ts.themes["base16-ocean.dark"];

    let mut highlighter = HighlightLines::new(syntax, theme);
    let mut html = String::new();
    for line in LinesWithEndings::from(&code) {
        let ranges = highlighter.highlight_line(line, &ss).unwrap();
        let line_html =
            styled_line_to_highlighted_html(&ranges[..], IncludeBackground::No).unwrap();
        html.push_str(&line_html);
    }

    TokenStream::from(quote! { #html })
}
