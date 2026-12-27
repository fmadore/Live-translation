//! Shared code for Live Translation's local transcription helpers (`whisper-vulkan` and
//! `transcribe-helper`) and the desktop core: framed IPC messages, the loop that answers them,
//! pinned model-file verification, sentence-boundary punctuation and how many threads to decode
//! with. Deliberately free of speech-library dependencies so neither helper's ggml ever meets the
//! other's.

pub mod protocol;
pub mod sentence;
pub mod serve;
pub mod threads;
pub mod verify;
