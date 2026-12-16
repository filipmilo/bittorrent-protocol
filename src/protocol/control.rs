use crate::tui::ProgressEvent;

pub fn encode_line(event: &ProgressEvent) -> String {
    let mut line = serde_json::to_string(event).expect("progress events must be serializable");
    line.push('\n');
    line
}

pub fn decode_line(line: &str) -> Result<ProgressEvent, String> {
    serde_json::from_str(line).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tui::{PeerPhase, PeerRow};

    #[test]
    fn every_event_kind_round_trips() {
        let events = [
            ProgressEvent::Started {
                total_pieces: 3,
                piece_length: 4,
                output_path: "x\ny".into(),
                already_have: 1,
            },
            ProgressEvent::TrackerQuery,
            ProgressEvent::TrackerPeers { count: 2 },
            ProgressEvent::PeersDiscovered { count: 3 },
            ProgressEvent::PieceDownloaded,
            ProgressEvent::Peers(vec![PeerRow {
                ip: "1.2.3.4".into(),
                phase: PeerPhase::Choked,
                available_pieces: 2,
                in_flight: Some(1),
            }]),
            ProgressEvent::HashMismatch { index: 9 },
            ProgressEvent::EndGame,
            ProgressEvent::Failed { reason: "r".into() },
            ProgressEvent::Completed,
        ];

        events.iter().for_each(|event| {
            let line = encode_line(event);
            assert!(line.ends_with('\n') && !line.trim_end().contains('\n'));
            assert_eq!(
                format!("{:?}", decode_line(&line).unwrap()),
                format!("{event:?}")
            );
        });
        assert!(decode_line("{").is_err());
    }
}
