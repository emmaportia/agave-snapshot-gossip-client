use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::scraper::SnapshotInfo;

/// Represents the type of snapshot available
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SnapshotType {
    Full,
    Incremental,
}

/// Response model for the `/snapshot/latest` endpoint
/// Uses an untagged enum to represent two distinct response variants
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum SnapshotMetadataResponse {
    Available(AvailableSnapshot),
    Unavailable(UnavailableSnapshot),
}

/// Response model when a snapshot is available
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AvailableSnapshot {
    pub available: bool,
    pub slot: u64,
    pub snapshot_type: SnapshotType,
    pub timestamp: String,
    pub hash: String,
    pub url: String,
    pub redirect: bool,
    pub source: String,
}

/// Response model when no snapshot is available
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UnavailableSnapshot {
    pub available: bool,
    pub message: String,
}

impl SnapshotMetadataResponse {
    /// Creates an unavailable response with a custom message
    pub fn unavailable(message: impl Into<String>) -> Self {
        Self::Unavailable(UnavailableSnapshot {
            available: false,
            message: message.into(),
        })
    }

    /// Creates an available response from SnapshotInfo
    ///
    /// # Arguments
    /// * `info` - The snapshot information to convert
    /// * `snapshot_type` - The type of snapshot (full or incremental)
    /// * `redirect` - Whether the response will redirect to the snapshot URL
    /// * `source` - The source node identifier or address
    pub fn available(
        info: &SnapshotInfo,
        snapshot_type: SnapshotType,
        redirect: bool,
        source: impl Into<String>,
    ) -> Self {
        // Select the appropriate hash and URL based on snapshot type
        let (hash, url) = match snapshot_type {
            SnapshotType::Full => (
                info.full_snapshot_hash.clone(),
                info.full_snapshot_url.clone(),
            ),
            SnapshotType::Incremental => (
                info.incremental_snapshot_hash.clone(),
                info.incremental_snapshot_url.clone(),
            ),
        };

        // Convert Unix timestamp (u64) to ISO 8601 string
        let timestamp = DateTime::<Utc>::from_timestamp(info.timestamp as i64, 0)
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_else(|| "1970-01-01T00:00:00Z".to_string());

        Self::Available(AvailableSnapshot {
            available: true,
            slot: info.slot,
            snapshot_type,
            timestamp,
            hash,
            url,
            redirect,
            source: source.into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unavailable_snapshot_serialization() {
        let response = SnapshotMetadataResponse::unavailable("no snapshot available");

        let json = serde_json::to_value(&response).expect("Failed to serialize");

        // Verify the JSON structure matches the PRD specification
        assert_eq!(json["available"], false);
        assert_eq!(json["message"], "no snapshot available");

        // Ensure no extra fields are present
        let obj = json.as_object().expect("Should be an object");
        assert_eq!(
            obj.len(),
            2,
            "Should only have 'available' and 'message' fields"
        );
    }

    #[test]
    fn test_unavailable_snapshot_json_format() {
        let response = SnapshotMetadataResponse::unavailable("no snapshot available");

        let json_string = serde_json::to_string(&response).expect("Failed to serialize");
        let parsed: serde_json::Value =
            serde_json::from_str(&json_string).expect("Failed to parse");

        // Verify exact JSON structure
        assert_eq!(parsed["available"], false);
        assert_eq!(parsed["message"], "no snapshot available");
    }

    #[test]
    fn test_available_full_snapshot_serialization() {
        let snapshot_info = SnapshotInfo {
            solana_version: "1.18.0".to_string(),
            solana_feature_set: 12345,
            genesis_hash: "test_genesis_hash".to_string(),
            slot: 12345678,
            timestamp: 1728217200, // 2024-10-06T12:00:00Z
            timestamp_human: "2024-10-06T12:00:00Z".to_string(),
            status: "completed".to_string(),
            uploaded_by: "test_node".to_string(),
            full_snapshot_hash: "abcdef1234567890".to_string(),
            full_snapshot_slot: 12345678,
            full_snapshot_url: "https://node.example.com/snapshots/12345678/full.tar.bz2"
                .to_string(),
            incremental_snapshot_hash: "".to_string(),
            incremental_snapshot_slot: 0,
            incremental_snapshot_url: "".to_string(),
        };

        let response = SnapshotMetadataResponse::available(
            &snapshot_info,
            SnapshotType::Full,
            false,
            "node-id-or-address",
        );

        let json = serde_json::to_value(&response).expect("Failed to serialize");

        // Verify all required fields are present and correct
        assert_eq!(json["available"], true);
        assert_eq!(json["slot"], 12345678);
        assert_eq!(json["snapshot_type"], "full");
        assert_eq!(json["timestamp"], "2024-10-06T12:00:00+00:00");
        assert_eq!(json["hash"], "abcdef1234567890");
        assert_eq!(
            json["url"],
            "https://node.example.com/snapshots/12345678/full.tar.bz2"
        );
        assert_eq!(json["redirect"], false);
        assert_eq!(json["source"], "node-id-or-address");

        // Ensure all expected fields are present
        let obj = json.as_object().expect("Should be an object");
        assert_eq!(obj.len(), 8, "Should have exactly 8 fields");
    }

    #[test]
    fn test_available_incremental_snapshot_serialization() {
        let snapshot_info = SnapshotInfo {
            solana_version: "1.18.0".to_string(),
            solana_feature_set: 12345,
            genesis_hash: "test_genesis_hash".to_string(),
            slot: 12345900,
            timestamp: 1728220800, // 2024-10-06T13:00:00Z
            timestamp_human: "2024-10-06T13:00:00Z".to_string(),
            status: "completed".to_string(),
            uploaded_by: "test_node".to_string(),
            full_snapshot_hash: "abcdef1234567890".to_string(),
            full_snapshot_slot: 12345678,
            full_snapshot_url: "https://node.example.com/snapshots/12345678/full.tar.bz2"
                .to_string(),
            incremental_snapshot_hash: "fedcba0987654321".to_string(),
            incremental_snapshot_slot: 12345900,
            incremental_snapshot_url:
                "https://node.example.com/snapshots/12345900/incremental.tar.bz2".to_string(),
        };

        let response = SnapshotMetadataResponse::available(
            &snapshot_info,
            SnapshotType::Incremental,
            true,
            "another-node",
        );

        let json = serde_json::to_value(&response).expect("Failed to serialize");

        // Verify all required fields with incremental snapshot data
        assert_eq!(json["available"], true);
        assert_eq!(json["slot"], 12345900);
        assert_eq!(json["snapshot_type"], "incremental");
        assert_eq!(json["timestamp"], "2024-10-06T13:00:00+00:00");
        assert_eq!(json["hash"], "fedcba0987654321");
        assert_eq!(
            json["url"],
            "https://node.example.com/snapshots/12345900/incremental.tar.bz2"
        );
        assert_eq!(json["redirect"], true);
        assert_eq!(json["source"], "another-node");
    }

    #[test]
    fn test_snapshot_type_serialization() {
        // Test that SnapshotType serializes correctly
        let full = SnapshotType::Full;
        let incremental = SnapshotType::Incremental;

        let full_json = serde_json::to_string(&full).expect("Failed to serialize");
        let incremental_json = serde_json::to_string(&incremental).expect("Failed to serialize");

        assert_eq!(full_json, "\"full\"");
        assert_eq!(incremental_json, "\"incremental\"");
    }

    #[test]
    fn test_timestamp_conversion_edge_cases() {
        // Test timestamp at epoch
        let info = SnapshotInfo {
            solana_version: "1.18.0".to_string(),
            solana_feature_set: 12345,
            genesis_hash: "test_genesis_hash".to_string(),
            slot: 0,
            timestamp: 0,
            timestamp_human: "1970-01-01T00:00:00Z".to_string(),
            status: "completed".to_string(),
            uploaded_by: "test_node".to_string(),
            full_snapshot_hash: "hash".to_string(),
            full_snapshot_slot: 0,
            full_snapshot_url: "https://example.com/snapshot.tar.bz2".to_string(),
            incremental_snapshot_hash: "".to_string(),
            incremental_snapshot_slot: 0,
            incremental_snapshot_url: "".to_string(),
        };

        let response =
            SnapshotMetadataResponse::available(&info, SnapshotType::Full, false, "test_source");

        let json = serde_json::to_value(&response).expect("Failed to serialize");
        assert_eq!(json["timestamp"], "1970-01-01T00:00:00+00:00");
    }

    #[test]
    fn test_complete_json_output_format() {
        // Test that the complete JSON output matches the PRD specification exactly
        let snapshot_info = SnapshotInfo {
            solana_version: "1.18.0".to_string(),
            solana_feature_set: 12345,
            genesis_hash: "test_genesis_hash".to_string(),
            slot: 12345678,
            timestamp: 1728217200,
            timestamp_human: "2024-10-06T12:00:00Z".to_string(),
            status: "completed".to_string(),
            uploaded_by: "test_node".to_string(),
            full_snapshot_hash: "abcdef1234567890".to_string(),
            full_snapshot_slot: 12345678,
            full_snapshot_url: "https://node.example.com/snapshots/12345678/full.tar.bz2"
                .to_string(),
            incremental_snapshot_hash: "".to_string(),
            incremental_snapshot_slot: 0,
            incremental_snapshot_url: "".to_string(),
        };

        let response = SnapshotMetadataResponse::available(
            &snapshot_info,
            SnapshotType::Full,
            false,
            "node-id-or-address",
        );

        let json_string = serde_json::to_string_pretty(&response).expect("Failed to serialize");

        // Verify the JSON can be parsed and has correct structure
        let parsed: serde_json::Value =
            serde_json::from_str(&json_string).expect("Failed to parse");

        assert!(parsed.is_object());
        assert_eq!(parsed.as_object().unwrap().len(), 8);
        assert!(parsed.get("available").is_some());
        assert!(parsed.get("slot").is_some());
        assert!(parsed.get("snapshot_type").is_some());
        assert!(parsed.get("timestamp").is_some());
        assert!(parsed.get("hash").is_some());
        assert!(parsed.get("url").is_some());
        assert!(parsed.get("redirect").is_some());
        assert!(parsed.get("source").is_some());
    }
}
