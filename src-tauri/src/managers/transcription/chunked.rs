//! Long-form chunked decoding, shared by a live recording and a batch clip:
//! both cut the same audio at the same pauses and decode it the same way.

use std::time::{Duration, Instant};

use log::{debug, info};
use transcribe_cpp::Transcript;

use super::{emit_stream_text, RunSetup, TranscriptionManager};
use crate::audio_toolkit::chunking::{join_transcripts, Chunker};
use crate::engine_supervisor::{CancelMark, EngineError, LoadedInfo};
use crate::language_detection::Plan;
use crate::managers::audio::create_detector;
use crate::settings::{AppSettings, VadBackend};

/// How a chunked decode's runs are set up: known up front (a whole clip), or
/// once the first chunk's audio can pick the language (a live recording).
pub(super) enum ChunkSetup {
    Ready(Box<RunSetup>),
    Pending(Box<PendingSetup>),
}

/// What a chunked decode's setup is resolved from.
pub(super) struct PendingSetup {
    pub plan: Plan,
    pub info: LoadedInfo,
    pub settings: AppSettings,
}

impl ChunkSetup {
    /// The setup, resolving a pending one with `audio`.
    fn resolve(&mut self, tm: &TranscriptionManager, audio: &[f32]) -> &RunSetup {
        if let Self::Pending(pending) = self {
            let setup = tm.setup_for(&pending.info, &pending.settings, &pending.plan, audio);
            *self = Self::Ready(Box::new(setup));
        }
        match self {
            Self::Ready(setup) => setup,
            Self::Pending(_) => unreachable!("resolved above"),
        }
    }
}

/// Cuts audio at pauses as it arrives and decodes each chunk once its cut is
/// certain, so a recording has only its last chunk left when it stops.
pub(super) struct ChunkedDecode<'a> {
    tm: &'a TranscriptionManager,
    /// Every chunk's run stops with one cancel.
    mark: CancelMark,
    setup: ChunkSetup,
    model_id: String,
    chunker: Chunker,
    transcripts: Vec<Transcript>,
    /// The first run that failed or was cancelled; nothing more is decoded
    /// after it.
    failure: Option<EngineError>,
    /// Shows drafts of the audio not in a chunk yet, if on.
    drafts: Option<Drafts>,
}

/// When the next draft is due.
#[derive(Default)]
struct Drafts {
    /// Samples there were at the last draft.
    at: usize,
    /// What the last draft took.
    took: Duration,
    count: usize,
    /// The last draft and the audio it covers, `from..at` in samples. When the
    /// recording ends with no more audio, it is the result.
    last: Option<(usize, Transcript)>,
}

/// New audio needed for another draft.
const DRAFT_EVERY_SAMPLES: usize = 16_000 * 7 / 10;

impl<'a> ChunkedDecode<'a> {
    pub(super) fn new(
        tm: &'a TranscriptionManager,
        mark: CancelMark,
        setup: ChunkSetup,
        model_id: &str,
        backend: VadBackend,
    ) -> Self {
        // The VAD is only loaded if the audio turns out long enough to cut.
        let app_handle = tm.app_handle.clone();
        Self {
            tm,
            mark,
            setup,
            model_id: model_id.to_string(),
            chunker: Chunker::new(Box::new(move || create_detector(backend, &app_handle))),
            transcripts: Vec::new(),
            failure: None,
            drafts: None,
        }
    }

    /// Shows drafts from now on; see [`draft`](Self::draft).
    pub(super) fn show_drafts(&mut self) {
        self.drafts = Some(Drafts::default());
    }

    /// Decodes the audio not in a chunk yet and shows it as tentative text
    /// after the chunks' own. A draft that fails is just not shown. Waits for
    /// new audio worth twice what the last draft took, so a slow model drafts
    /// less often instead of falling behind.
    ///
    /// `paused` says no audio has come for a moment. The user may be about to
    /// stop, so whatever is new is drafted at once and the result is ready,
    /// unless the pending audio is long enough to be cut when they do.
    pub(super) fn draft(&mut self, paused: bool) {
        let total = self.chunker.samples();
        let Some(drafts) = &mut self.drafts else {
            return;
        };
        let busy = (drafts.took.as_secs_f64() * 2.0 * 16_000.0) as usize;
        let due = if paused && !self.chunker.cuts_at_finish() {
            1
        } else {
            DRAFT_EVERY_SAMPLES.max(busy)
        };
        if self.failure.is_some() || total - drafts.at < due {
            return;
        }
        let audio = self.chunker.pending().to_vec();
        if audio.is_empty() {
            return;
        }
        drafts.at = total;
        drafts.last = None;
        let from = total - audio.len();
        let run_options = self.setup.resolve(self.tm, &audio).run_options.clone();
        let started = Instant::now();
        let draft = self
            .tm
            .run_batch(self.mark, audio, &run_options, &self.model_id);
        drafts.took = started.elapsed();
        match draft {
            Ok(draft) => {
                drafts.count += 1;
                debug!("Draft {} took {:?}", drafts.count, drafts.took);
                let texts: Vec<&str> = self.transcripts.iter().map(|t| t.text.as_str()).collect();
                emit_stream_text(
                    &self.tm.app_handle,
                    &join_transcripts(&texts),
                    draft.text.trim(),
                );
                drafts.last = Some((from, draft));
            }
            Err(e) => {
                debug!("Drafts stopped: {}", e);
                self.drafts = None;
            }
        }
    }

    /// A whole clip's chunks, decoded in order, and the setup they ran with.
    pub(super) fn decode_clip(
        tm: &'a TranscriptionManager,
        mark: CancelMark,
        setup: ChunkSetup,
        audio: Vec<f32>,
        model_id: &str,
        backend: VadBackend,
    ) -> Result<(Vec<Transcript>, RunSetup), EngineError> {
        let mut decode = Self::new(tm, mark, setup, model_id, backend);
        decode.push(audio);
        decode.finish()
    }

    /// Samples pushed so far.
    pub(super) fn samples(&self) -> usize {
        self.chunker.samples()
    }

    /// Chunks decoded so far.
    pub(super) fn decoded(&self) -> usize {
        self.transcripts.len()
    }

    /// Whether a failure already ended the decode; [`finish`](Self::finish)
    /// reports it.
    pub(super) fn failed(&self) -> bool {
        self.failure.is_some()
    }

    /// Adds audio, decoding each chunk it makes certain.
    pub(super) fn push(&mut self, pcm: Vec<f32>) {
        if self.failure.is_some() {
            return;
        }
        let chunks = self.chunker.push(pcm);
        self.decode(chunks);
    }

    /// Decodes what is left. Every chunk's transcript in order and the setup
    /// they ran with, or the run that failed or was cancelled.
    pub(super) fn finish(mut self) -> Result<(Vec<Transcript>, RunSetup), EngineError> {
        if self.failure.is_none() {
            let total = self.chunker.samples();
            let from = total - self.chunker.pending().len();
            let drafted = self
                .drafts
                .take()
                .filter(|drafts| drafts.at == total)
                .and_then(|drafts| drafts.last)
                .filter(|(start, _)| *start == from);
            let chunks = self.chunker.finish();
            match drafted {
                // One chunk of exactly the audio the last draft decoded, with
                // the same options: decoding it again gives the same text.
                Some((_, transcript)) if chunks.len() == 1 => {
                    info!("The last draft covers the rest of the recording; using it");
                    self.transcripts.push(transcript);
                }
                _ => self.decode(chunks),
            }
        }
        if let Some(failure) = self.failure {
            return Err(failure);
        }
        if self.transcripts.len() > 1 {
            info!(
                "Decoded {:.1}s of audio in {} chunks",
                self.samples() as f64 / 16_000.0,
                self.transcripts.len()
            );
        }
        // No chunk at all (no audio) still needs a setup to finish with.
        self.setup.resolve(self.tm, &[]);
        let ChunkSetup::Ready(setup) = self.setup else {
            unreachable!("resolved above")
        };
        Ok((self.transcripts, *setup))
    }

    fn decode(&mut self, chunks: Vec<Vec<f32>>) {
        for chunk in chunks {
            if self.failure.is_some() {
                return;
            }
            // The first chunk picks the language for every chunk.
            let run_options = self.setup.resolve(self.tm, &chunk).run_options.clone();
            let audio_secs = chunk.len() as f64 / 16_000.0;
            let started = Instant::now();
            match self
                .tm
                .run_batch(self.mark, chunk, &run_options, &self.model_id)
            {
                Ok(transcript) => {
                    self.transcripts.push(transcript);
                    // Real-time factor: audio seconds decoded per second of
                    // wall clock. Floored so a near-instant decode reports a
                    // large factor instead of infinity.
                    let elapsed_secs = started.elapsed().as_secs_f64().max(1e-6);
                    info!(
                        "Decoded long-form chunk {} ({:.1}s of audio) in {:.2}s ({:.0}x real time)",
                        self.transcripts.len(),
                        audio_secs,
                        elapsed_secs,
                        audio_secs / elapsed_secs
                    );
                }
                Err(e) => {
                    info!("Chunk decoding stopped: {}", e);
                    self.failure = Some(e);
                }
            }
        }
    }
}
