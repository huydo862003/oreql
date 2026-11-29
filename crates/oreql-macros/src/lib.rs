mod define_dialect_config;
mod define_syntax_variant;
mod diagnostic;
mod multi_arena;
mod utils;

use proc_macro::TokenStream;

/// Defines a node handle and its corresponding SOA arena
///
/// ```ignore
/// define_multi_arena! {
///   pub struct GreenNode {
///     kind: u16,
///     offset: u32,
///   }
/// }
///
/// let mut arena = GreenNodeMultiArena::new();
/// let node = arena.push(42u16, 100u32);
/// assert_eq!(node.kind(&arena), 42);
/// ```
#[proc_macro]
pub fn define_multi_arena(input: TokenStream) -> TokenStream {
  multi_arena::define_multi_arena_impl(input)
}

/// Defines a diagnostic kind enum with `#[message]` attributes
///
/// ```ignore
/// #[oreql_macros::diagnostic_kind]
/// pub enum DiagnosticKind {
///   #[message("unterminated string literal")]
///   UnterminatedString,
///   #[message("unexpected character '{encountered}'")]
///   UnexpectedChar { encountered: char },
/// }
///
/// let diagnostic = DiagnosticKind::UnterminatedString;
/// assert_eq!(diagnostic.code_str(), "unterminated-string");
/// assert_eq!(diagnostic.message(), "unterminated string literal");
/// ```
#[proc_macro_attribute]
pub fn diagnostic_kind(attr: TokenStream, item: TokenStream) -> TokenStream {
  diagnostic::diagnostic_kind_impl(attr, item)
}

/// Unified syntax definition: enum + typed AST + groups in one macro
///
/// ```ignore
/// define_syntax_variant! {
///   #[repr(u16)]
///   pub enum SyntaxKind {
///     group token {
///       Whitespace,
///       Number,
///     }
///     group node {
///       group statement {
///         SelectStatement {
///           from_clause: Option<FromClause>,
///         },
///       }
///       group clause {
///         FromClause,
///       }
///     }
///   }
/// }
/// ```
#[proc_macro]
pub fn define_syntax_variant(input: TokenStream) -> TokenStream {
  define_syntax_variant::define_syntax_variant_impl(input)
}

/// Define a dialect configuration struct with `Default`, `Clone`, and a builder
///
/// ```ignore
/// define_dialect_config! {
///   pub struct DialectParserConfig {
///     pub ddl_keywords: SyntaxKindSet = [KeywordCreate].into_iter().collect(),
///     pub all_keywords: SyntaxKindSet = fn(ddl_keywords) { ddl_keywords.clone() },
///   }
/// }
/// ```
///
/// Generates:
///
/// ```ignore
/// #[derive(Clone)]
/// pub struct DialectParserConfig {
///   pub ddl_keywords: SyntaxKindSet,
///   pub all_keywords: SyntaxKindSet,
/// }
///
/// impl Default for DialectParserConfig { ... }
/// impl DialectParserConfig {
///   pub fn builder() -> __DialectParserConfigBuilder { ... }
/// }
///
/// #[doc(hidden)]
/// #[derive(Default)]
/// pub struct __DialectParserConfigBuilder { ... }
///
/// impl __DialectParserConfigBuilder {
///   pub fn with_ddl_keywords(mut self, ddl_keywords: SyntaxKindSet) -> Self { ... }
///   pub fn with_all_keywords(mut self, all_keywords: SyntaxKindSet) -> Self { ... }
///   pub fn build(self) -> DialectParserConfig { ... }
/// }
/// ```
#[proc_macro]
pub fn define_dialect_config(input: TokenStream) -> TokenStream {
  define_dialect_config::define_dialect_config_impl(input)
}
