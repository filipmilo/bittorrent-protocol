use super::{
    bencode::Bencode,
    connection_manager::ConnectionManager,
    file_serializer::FileSerializer,
    piece_layout::PieceLayout,
    torrent_file::{Info, TorrentFile},
    tracker::{TrackerRequest, TrackerResponse},
    utils::sha1,
};
use nanoid::nanoid;

pub struct DownloadTask {
    progress_tx: std::sync::mpsc::Sender<crate::tui::ProgressEvent>,
}

impl DownloadTask {
    pub fn new(progress_tx: std::sync::mpsc::Sender<crate::tui::ProgressEvent>) -> Self {
        Self { progress_tx }
    }

    pub async fn download(&self, file_path: String) {
        let file = std::fs::read(file_path)
            .expect("Can't open torrent file.")
            .iter()
            .map(|it| it.clone())
            .collect::<Vec<u8>>();

        let torrent = Self::parse_file(file);

        if let Ok(torr) = torrent {
            tracing::info!(
                "Piece Length for this torrent :{:?}",
                torr.info.piece_length
            );

            let serializer = Self::open_file_serializer(&torr.info);

            let layout = PieceLayout::new(
                torr.info.piece_length,
                torr.info
                    .length
                    .expect("Multi file downloads not supported."),
            );

            let pieces = torr
                .info
                .pieces
                .chunks(20)
                .map(|chunk| {
                    chunk
                        .iter()
                        .map(|&byte| format!("%{:02x}", byte))
                        .collect::<String>()
                })
                .collect::<Vec<String>>();

            let _ = self.progress_tx.send(crate::tui::ProgressEvent::Started {
                total_pieces: pieces.len(),
                piece_length: torr.info.piece_length,
                output_path: torr.info.name.clone(),
            });

            let (raw_info_hash, info_hash) = sha1(&torr.info_raw);

            let peer_id = format!("-RS0001-{}", nanoid!(12));

            let tracker_request = TrackerRequest::from(
                torr.announce,
                info_hash,
                peer_id.clone(),
                6881,
                torr.info.length.unwrap(),
            );

            let _ = self
                .progress_tx
                .send(crate::tui::ProgressEvent::TrackerQuery);

            let response = tracker_request.fetch_peer_info().await;

            if let Ok(resp) = response {
                match resp {
                    TrackerResponse::Success(peer_info) => {
                        let ip_v4_peers = peer_info.ip_v4_peers();

                        let _ = self
                            .progress_tx
                            .send(crate::tui::ProgressEvent::TrackerPeers {
                                count: ip_v4_peers.len(),
                            });

                        ConnectionManager::new(
                            layout,
                            &ip_v4_peers,
                            raw_info_hash,
                            peer_id,
                            pieces,
                            peer_info.interval,
                            tracker_request,
                            serializer.unwrap(),
                            self.progress_tx.clone(),
                        )
                        .download()
                        .await;
                    }

                    TrackerResponse::Failure(err) => {
                        tracing::info!("{:?}", err);
                    }
                }
            }
        }
    }

    fn parse_file(file: Vec<u8>) -> Result<TorrentFile, String> {
        let decoded_dictionary = Bencode::decode_dict(file)?;

        TorrentFile::try_from(decoded_dictionary)
    }

    fn open_file_serializer(info: &Info) -> Result<FileSerializer, std::io::Error> {
        match info.length {
            Some(length) => FileSerializer::new(&info.name, info.piece_length, length),
            None => panic!("Multi file donwloads not supported."),
        }
    }
}
