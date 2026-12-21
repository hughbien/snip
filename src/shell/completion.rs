use clap::Command;
use clap_complete::{CompleteEnv, CompletionCandidate};

use crate::store;

pub fn handle_completion(factory: fn() -> Command) {
    CompleteEnv::with_factory(factory)
        .var("SNIP_COMPLETE")
        .complete();
}

pub fn snippet_candidates() -> Vec<CompletionCandidate> {
    let Ok(root) = store::snippet_root() else {
        return Vec::new();
    };
    let Ok(snippets) = store::list_snippets(&root) else {
        return Vec::new();
    };
    snippets
        .into_iter()
        .map(|snippet| CompletionCandidate::new(snippet.name))
        .collect()
}
