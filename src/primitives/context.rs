use leptos::prelude::*;

/// Like `expect_context`, but with a helpful error message naming the
/// child and parent components when the context is missing.
///
/// # Panics
///
/// Panics if the context `T` is not found, i.e. the child component is
/// rendered outside its expected parent.
pub fn expect_component_context<T: Clone + Send + Sync + 'static>(
    child: &str,
    parent: &str,
) -> T {
    use_context::<T>().unwrap_or_else(|| {
        panic!("<{child}> must be used within a <{parent}> component")
    })
}
