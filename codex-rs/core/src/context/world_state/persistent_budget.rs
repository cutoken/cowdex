use super::PreviousSectionState;
use super::WorldStateHash;
use super::WorldStateSection;
use crate::context::ContextualUserFragment;
use codex_protocol::openai_models::PersistentTurnBudget;
use codex_utils_output_truncation::TruncationPolicy;
use codex_utils_output_truncation::truncate_text;

#[derive(Default, Clone)]
pub(crate) struct PersistentBudget {
    turn: String,
    instructions: String,
    deadline: String,
}

impl PersistentBudget {
    pub(crate) fn new(turn: &str, budget: &PersistentTurnBudget, deadline: &str) -> Self {
        Self {
            turn: turn.to_owned(),
            instructions: truncate_text(&budget.instructions, TruncationPolicy::Tokens(768)),
            deadline: truncate_text(
                &budget.deadline_template.replace("{{ deadline }}", deadline),
                TruncationPolicy::Tokens(128),
            ),
        }
    }
}

impl ContextualUserFragment for PersistentBudget {
    fn role(&self) -> &'static str {
        "developer"
    }
    fn markers(&self) -> (&'static str, &'static str) {
        Self::type_markers()
    }
    fn type_markers() -> (&'static str, &'static str) {
        ("<persistent_turn_budget>", "</persistent_turn_budget>")
    }
    fn body(&self) -> String {
        format!("\n{}\n{}\n", self.instructions, self.deadline)
    }
}

impl WorldStateSection for PersistentBudget {
    const ID: &'static str = "persistent_turn_budget";
    type Snapshot = (String, WorldStateHash, String);
    fn snapshot(&self) -> Self::Snapshot {
        (
            self.turn.clone(),
            WorldStateHash::from_fragment(&Self {
                deadline: String::new(),
                ..self.clone()
            }),
            self.deadline.clone(),
        )
    }
    fn matches_legacy_fragment(role: &str, text: &str) -> bool {
        role == "developer" && Self::matches_text(text)
    }
    fn has_retained_fragment_matcher() -> bool {
        true
    }
    fn matches_retained_fragment(role: &str, text: &str) -> bool {
        Self::matches_legacy_fragment(role, text)
    }
    fn render_diff(
        &self,
        previous: PreviousSectionState<'_, Self::Snapshot>,
    ) -> Option<Box<dyn ContextualUserFragment>> {
        let current = self.snapshot();
        let mut message = self.clone();
        match previous {
            PreviousSectionState::Known(old) if old == &current => return None,
            PreviousSectionState::Absent if self.turn.is_empty() => return None,
            _ if self.turn.is_empty() => {
                message.instructions =
                    "The previous reasoning budget and deadline no longer apply.".into()
            }
            PreviousSectionState::Known(old) if old.0 == current.0 && old.1 == current.1 => {
                message.instructions.clear()
            }
            _ => {}
        }
        Some(Box::new(message))
    }
}
