#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TranscriptionProvider {
    #[default]
    Disabled,
    FasterWhisper,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReasoningProvider {
    #[default]
    Disabled,
    Ollama,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProviderSelection {
    pub transcription: TranscriptionProvider,
    pub reasoning: ReasoningProvider,
}

#[cfg(test)]
mod tests {
    use super::{ProviderSelection, ReasoningProvider, TranscriptionProvider};

    #[test]
    fn provider_selections_can_be_changed_independently() {
        let defaults = ProviderSelection::default();

        let transcription_enabled = ProviderSelection {
            transcription: TranscriptionProvider::FasterWhisper,
            ..defaults
        };
        assert_eq!(transcription_enabled.reasoning, ReasoningProvider::Disabled);

        let reasoning_enabled = ProviderSelection {
            reasoning: ReasoningProvider::Ollama,
            ..defaults
        };
        assert_eq!(
            reasoning_enabled.transcription,
            TranscriptionProvider::Disabled
        );
    }
}
