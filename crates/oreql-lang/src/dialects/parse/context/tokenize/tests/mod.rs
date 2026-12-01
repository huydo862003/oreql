mod comments;
mod delimiters;
mod edge_cases;
mod identifiers;
mod numbers;
mod operators;
mod strings;
mod trivia;

use super::*;
use crate::OreqlStringPool;
use crate::dialects::parse::DialectParser;

struct TestDialect;
impl DialectParser for TestDialect {}

pub(super) use crate::assert_token_stream;
pub(super) use crate::tests::utils::{tokenize_and_diagnostic_snapshot, tokenize_snapshot};
