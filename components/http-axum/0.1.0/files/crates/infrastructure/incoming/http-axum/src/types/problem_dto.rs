//! The `ProblemDto` wire shape.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::FieldErrorDto;

/// RFC 9457 problem details: the single HTTP error shape.
///
/// `code` is the stable machine-readable identifier clients switch
/// on; `detail` is human-readable and may change. `correlation_id`
/// matches the `x-correlation-id` response header and the server
/// log line for the same request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProblemDto {
    /// Problem type URI (`about:blank` when `code` carries the
    /// specific meaning, per RFC 9457).
    #[serde(rename = "type")]
    pub type_: String,
    /// Short summary of the problem type.
    pub title: String,
    /// HTTP status code.
    pub status: u16,
    /// Human-readable explanation of this occurrence.
    pub detail: String,
    /// Stable machine-readable error code.
    pub code: String,
    /// Correlation ID for log lookup.
    pub correlation_id: String,
    /// Field-level errors, present for validation failures.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub errors: Option<Vec<FieldErrorDto>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn problem_dto_omits_errors_when_absent() {
        let problem = ProblemDto {
            type_: "about:blank".to_owned(),
            title: "Not Found".to_owned(),
            status: 404,
            detail: "note not found".to_owned(),
            code: "not_found".to_owned(),
            correlation_id: "abc".to_owned(),
            errors: None,
        };
        let json = serde_json::to_value(&problem).unwrap();
        assert_eq!(json["type"], "about:blank");
        assert!(json.get("errors").is_none());
        // Round-trip: the shape clients parse is the shape we
        // emit.
        let parsed: ProblemDto = serde_json::from_value(json).unwrap();
        assert_eq!(parsed, problem);
    }
}
