# bittorent-protocol

## What it is

A BitTorrent client written in Rust (tokio, ratatui) that downloads single- and multi-file torrents with a live terminal dashboard, can run headless or detached, and resumes after a crash or restart. It is leech-only for now (see [Protocol support](#protocol-support)).

<!-- screenshot: added once the CLI lands -->

## Install

_Written once the CLI lands._

## Usage

_Written once the CLI lands._

## Running in a container

_Written once the CLI lands._

## Protocol support

The table below lists what the client implements and what it does not.

| Feature | BEP | Status |
| --- | --- | --- |
| Bencode and metainfo (`.torrent`) parsing | [3](https://www.bittorrent.org/beps/bep_0003.html) | ✅ Supported |
| Single-file and multi-file torrents | [3](https://www.bittorrent.org/beps/bep_0003.html) | ✅ Supported |
| HTTP tracker announce with periodic re-announce | [3](https://www.bittorrent.org/beps/bep_0003.html) | ✅ Supported |
| Compact peer lists | [23](https://www.bittorrent.org/beps/bep_0023.html) | ✅ Supported |
| Peer wire handshake and every BEP 3 message (choke, unchoke, interested, not interested, have, bitfield, request, piece, cancel, keep-alive) | [3](https://www.bittorrent.org/beps/bep_0003.html) | ✅ Supported |
| Request pipelining | — | ✅ Supported |
| Rarest-first piece selection (random first pieces) | — | ✅ Supported |
| End-game mode | — | ✅ Supported |
| SHA-1 piece verification with retry on mismatch | [3](https://www.bittorrent.org/beps/bep_0003.html) | ✅ Supported |
| Sparse preallocation of files | — | ✅ Supported |
| Resume from saved progress | — | ✅ Supported |
| Incoming connections (nothing listens on the announced port) | [3](https://www.bittorrent.org/beps/bep_0003.html) | ❌ Missing |
| Uploading / seeding (peer requests are not served, no choking algorithm) | [3](https://www.bittorrent.org/beps/bep_0003.html) | ❌ Missing |
| UDP trackers | [15](https://www.bittorrent.org/beps/bep_0015.html) | ❌ Missing |
| Multi-tracker `announce-list` | [12](https://www.bittorrent.org/beps/bep_0012.html) | ❌ Missing |
| DHT | [5](https://www.bittorrent.org/beps/bep_0005.html) | ❌ Missing |
| Peer exchange (PEX) | [11](https://www.bittorrent.org/beps/bep_0011.html) | ❌ Missing |
| Magnet links and metadata exchange | [9](https://www.bittorrent.org/beps/bep_0009.html) | ❌ Missing |
| IPv6 peers (currently filtered out) | [7](https://www.bittorrent.org/beps/bep_0007.html) | ❌ Missing |
| Fast extension | [6](https://www.bittorrent.org/beps/bep_0006.html) | ❌ Missing |
| Protocol encryption (MSE/PE) | — | ❌ Missing |
| Padding files | [47](https://www.bittorrent.org/beps/bep_0047.html) | ❌ Missing |
| BitTorrent v2 | [52](https://www.bittorrent.org/beps/bep_0052.html) | ❌ Missing |
| Selective file download | — | ❌ Missing |
| Bandwidth limits | — | ❌ Missing |
| Managing many torrents in one process | — | ❌ Missing |

Because it neither accepts incoming connections nor uploads, the client is leech-only.

## Architecture

_Written once the CLI lands._

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for how to build, test and submit changes.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
