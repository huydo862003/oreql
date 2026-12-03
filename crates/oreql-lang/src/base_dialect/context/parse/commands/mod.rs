//! Parsers for utility and command statements split by domain:
//! - `session`: `SET`, `USE`, `DESCRIBE`, `CALL`, `SAVEPOINT`, `RELEASE`, `DECLARE`
//! - `io`: `COPY`, `LOAD`, `ATTACH`, `DETACH`
//! - `maintenance`: `LOCK`, `ANALYZE`, `VACUUM`, `PRAGMA`, `REFRESH`, `CACHE`, `UNCACHE`, `KILL`
//! - `introspection`: `SHOW`, `EXECUTE`, `FETCH`, `COMMENT ON`

mod introspection;
mod io;
mod maintenance;
mod session;

pub use introspection::{CommentConfig, ShowConfig};
pub use io::LoadConfig;
pub use maintenance::{AnalyzeConfig, KillConfig, PragmaConfig, VacuumConfig};
pub use session::SetConfig;

#[cfg(test)]
mod tests;

use crate::OreqlSyntaxKind;
use crate::base_dialect::context::ParserContext;

impl ParserContext<'_> {
  /// Check whether a token kind terminates a command statement
  #[inline]
  pub(super) fn is_at_command_end(kind: OreqlSyntaxKind) -> bool {
    matches!(
      kind,
      OreqlSyntaxKind::Eof | OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::CustomStatementDelimiter
    )
  }
}
