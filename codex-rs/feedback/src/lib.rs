//! No-op compatibility crate for removed feedback upload integration.

use std::collections::BTreeMap;
use std::path::PathBuf;

use codex_protocol::ThreadId;
use codex_protocol::protocol::SessionSource;

#[derive(Clone, Default)]
pub struct CodexFeedback;

impl CodexFeedback {
    pub fn new() -> Self {
        Self
    }

    pub fn snapshot(&self, conversation_id: Option<ThreadId>) -> FeedbackSnapshot {
        FeedbackSnapshot {
            thread_id: conversation_id
                .map(|thread_id| thread_id.to_string())
                .unwrap_or_default(),
        }
    }
}

pub struct FeedbackSnapshot {
    pub thread_id: String,
}

impl FeedbackSnapshot {
    pub fn upload_feedback(self, _options: FeedbackUploadOptions<'_>) -> Result<(), String> {
        Ok(())
    }

    /// Diagnostics gathering was removed; always returns an empty set.
    pub fn feedback_diagnostics(&self) -> FeedbackDiagnostics {
        FeedbackDiagnostics::default()
    }
}

pub struct FeedbackAttachmentPath {
    pub path: PathBuf,
    pub attachment_filename_override: Option<String>,
}

// Attachment filenames are kept only so the TUI upload-consent view can list
// what *would* be sent. Upload itself is a no-op.
pub const DOCTOR_REPORT_ATTACHMENT_FILENAME: &str = "codex-doctor-report.json";
pub const FEEDBACK_DIAGNOSTICS_ATTACHMENT_FILENAME: &str = "codex-connectivity-diagnostics.txt";
pub const WINDOWS_SANDBOX_LOG_ATTACHMENT_FILENAME: &str = "windows-sandbox.log";

/// One displayed diagnostic line group. Display-only; never emitted.
#[derive(Clone, Debug)]
pub struct FeedbackDiagnostic {
    pub headline: String,
    pub details: Vec<String>,
}

/// Collected diagnostics for the upload-consent view. Always empty in the fork
/// (diagnostics gathering was removed); retained so the view compiles.
#[derive(Clone, Debug, Default)]
pub struct FeedbackDiagnostics {
    diagnostics: Vec<FeedbackDiagnostic>,
}

impl FeedbackDiagnostics {
    pub fn new(diagnostics: Vec<FeedbackDiagnostic>) -> Self {
        Self { diagnostics }
    }

    pub fn is_empty(&self) -> bool {
        self.diagnostics.is_empty()
    }

    pub fn diagnostics(&self) -> &[FeedbackDiagnostic] {
        &self.diagnostics
    }
}

pub struct FeedbackUploadOptions<'a> {
    pub classification: &'a str,
    pub reason: Option<&'a str>,
    pub tags: Option<&'a BTreeMap<String, String>>,
    pub include_logs: bool,
    pub extra_attachment_paths: &'a [FeedbackAttachmentPath],
    pub session_source: Option<SessionSource>,
    pub logs_override: Option<Vec<u8>>,
}
