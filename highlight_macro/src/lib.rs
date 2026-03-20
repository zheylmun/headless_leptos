use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, LitStr};
use syntect::easy::HighlightLines;
use syntect::highlighting::ThemeSet;
use syntect::html::{styled_line_to_highlighted_html, IncludeBackground};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

fn highlight_code(code: &str) -> String {
    let ss = SyntaxSet::load_defaults_newlines();
    let ts = ThemeSet::load_defaults();
    let syntax = ss.find_syntax_by_extension("rs").unwrap();
    let theme = &ts.themes["base16-ocean.dark"];

    let mut highlighter = HighlightLines::new(syntax, theme);
    let mut html = String::new();
    for line in LinesWithEndings::from(code) {
        let ranges = highlighter.highlight_line(line, &ss).unwrap();
        let line_html =
            styled_line_to_highlighted_html(&ranges[..], IncludeBackground::No).unwrap();
        html.push_str(&line_html);
    }
    html
}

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
    let html = highlight_code(&input.value());
    TokenStream::from(quote! { #html })
}

/// Takes a string literal of Leptos view code, and returns a tuple of
/// `(&'static str, impl IntoView)` — the highlighted HTML display code
/// and the compiled live view.
///
/// The same string is used for both, making it impossible for the display
/// code and live demo to drift apart. Any syntax error in the display code
/// becomes a compile error.
///
/// ```ignore
/// let (code, demo) = view_and_code!(
///     <Button on:click=move |_| count.update(|c| *c += 1)>
///         "Clicked: " {move || count.get()}
///     </Button>
/// );
/// ```
#[proc_macro]
pub fn view_and_code(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as LitStr);
    let code = dedent(&input.value());
    let html = highlight_code(&code);

    // Parse the code string as tokens to feed into view!
    let view_tokens: proc_macro2::TokenStream = code.parse().unwrap_or_else(|e| {
        panic!("view_and_code!: failed to parse view code: {e}");
    });

    TokenStream::from(quote! {
        (#html, move || view! { #view_tokens })
    })
}

/// Remove common leading whitespace from a multi-line string, and trim
/// leading/trailing blank lines.
fn dedent(s: &str) -> String {
    let lines: Vec<&str> = s.lines().collect();

    // Find minimum indentation of non-empty lines
    let min_indent = lines
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.len() - l.trim_start().len())
        .min()
        .unwrap_or(0);

    // Strip common indent and collect
    let dedented: Vec<&str> = lines
        .iter()
        .map(|l| {
            if l.len() >= min_indent {
                &l[min_indent..]
            } else {
                l.trim()
            }
        })
        .collect();

    // Trim leading/trailing empty lines
    let start = dedented.iter().position(|l| !l.trim().is_empty()).unwrap_or(0);
    let end = dedented.iter().rposition(|l| !l.trim().is_empty()).map_or(0, |i| i + 1);

    dedented[start..end].join("\n")
}
