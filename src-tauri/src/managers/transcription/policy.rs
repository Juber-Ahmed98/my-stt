//! How audio is decoded: the one place the model's traits and the settings
//! choose between streaming, long-form chunking and a single run.

use crate::engine_supervisor::LoadedInfo;
use crate::settings::OverlayStyle;

/// What a model can do that decides how its audio is decoded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelTraits {
    /// Decodes audio incrementally as it is recorded.
    pub streaming: bool,
    /// Keeps its accuracy on audio longer than its native window in one run
    /// (whisper today).
    pub long_form: bool,
}

impl ModelTraits {
    /// The loaded model's own traits: the authority once a model is loaded.
    pub fn of(info: &LoadedInfo) -> Self {
        Self {
            streaming: info.capabilities.supports_streaming,
            // Cohere Transcribe 2 cuts long audio itself, but only once it has all
            // of it. Cut here instead, it is decoded while the user still talks.
            long_form: info.supports_long_form && info.arch != "cohere_v2",
        }
    }
}

/// How a recording is decoded while it is still going.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiveDecode {
    /// The model decodes the audio as it arrives.
    Stream,
    /// Long audio is cut at pauses and each chunk decoded once its cut is
    /// certain.
    Chunked,
    /// Nothing until the recording stops; then it is decoded in batch.
    None,
}

/// How a whole clip is decoded: a recording without a live result, a
/// re-transcribed history entry, or a file from the CLI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchDecode {
    /// Cut at pauses into chunks of about 15 s, each decoded in turn; a clip
    /// of 20 s or less is one chunk.
    Chunked,
    /// One run.
    Whole,
}

/// Streaming wins: a streaming model handles long audio itself. Otherwise
/// long audio is chunked unless the model keeps its accuracy on it.
pub fn live_decode(model: ModelTraits, long_form_chunking: bool) -> LiveDecode {
    if model.streaming {
        LiveDecode::Stream
    } else if long_form_chunking && !model.long_form {
        LiveDecode::Chunked
    } else {
        LiveDecode::None
    }
}

/// Whether a model that can't stream shows drafts while recording instead: the
/// audio since the last cut is decoded again and again. Only for models fast
/// enough to keep up, and only when the live overlay is there to show them.
pub fn live_drafts(model_id: &str, overlay: OverlayStyle, long_form_chunking: bool) -> bool {
    long_form_chunking
        && overlay == OverlayStyle::Live
        && model_id.contains("cohere-transcribe-2.0")
}

/// As live, except that a streaming model takes a whole clip in one run, as
/// it did before long-form chunking existed.
pub fn batch_decode(model: ModelTraits, long_form_chunking: bool) -> BatchDecode {
    if long_form_chunking && !model.long_form && !model.streaming {
        BatchDecode::Chunked
    } else {
        BatchDecode::Whole
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_cohere_2_with_the_live_overlay_shows_drafts() {
        let cohere = "handy-computer/cohere-transcribe-2.0-gguf/cohere-transcribe-2.0-Q8_0.gguf";
        assert!(live_drafts(cohere, OverlayStyle::Live, true));
        assert!(!live_drafts(cohere, OverlayStyle::Minimal, true));
        assert!(!live_drafts(cohere, OverlayStyle::Live, false));
        assert!(!live_drafts("whisper-large-v3", OverlayStyle::Live, true));
    }
}
