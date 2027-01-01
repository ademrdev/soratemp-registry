//! HTTP boundary types, one per file: wire DTOs, the RFC 9457
//! problem type, extractors and shared handler state.
//!
//! DTOs live in the incoming adapter that owns the boundary;
//! domain and application types are never exposed directly as
//! API shapes. TypeScript types are generated from the DTO
//! structs with ts-rs (`just gen-types`, output committed
//! under `web/src/lib/api/generated/`); never hand-edit the
//! generated files. The export directory is controlled by the
//! `TS_RS_EXPORT_DIR` environment variable at test time.

mod api_json;
mod app_state;
mod create_note_request;
mod field_error_dto;
mod note_dto;
mod problem;
mod problem_dto;
mod public_config;
mod public_config_dto;
mod serve_error;
mod update_note_request;

pub use api_json::ApiJson;
pub use app_state::AppState;
pub use create_note_request::CreateNoteRequest;
pub use field_error_dto::FieldErrorDto;
pub use note_dto::NoteDto;
pub use problem::{ProblemResponse, field_error};
pub use problem_dto::ProblemDto;
pub use public_config::PublicConfig;
pub use public_config_dto::PublicConfigDto;
pub use serve_error::ServeError;
pub use update_note_request::UpdateNoteRequest;
