//! Shared code for Live Translation's local transcription helpers (`whisper-vulkan` and
//! `transcribe-helper`) and the desktop core: framed IPC messages, the loop that answers them,
//! pinned model-file verification and sentence-boundary punctuation. Deliberately free of speech-library dependencies so neither
//! helper's ggml ever meets the other's.

pub mod protocol;
pub mod sentence;
pub mod serve;
pub mod verify;
