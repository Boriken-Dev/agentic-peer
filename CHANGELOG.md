# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Shared libraries of 2026-12-31

- Update both ends of a bridge link together. The link sends its stream window and maximum frame size on every connection, and its protocol names carry the version.
- Authenticated listeners with no origin list allow any page. With no listed origins, pairing and no-proof serving accept clients that omit the Origin header.
- The bridge keeps listening after a failed connection and pauses briefly when resources run out. A failed WebSocket listener ends the command. A failed WebTransport listener ends that listener and leaves WebSocket serving.

Renamed from coqui-agentic-peer: the repository is `Boriken-Dev/agentic-peer`, the crate `agentic-peer` (`agentic_peer::`). The home's environment variable `COQUI_AGENTIC_PEER_HOME` and its `coqui-agentic-peer` directory name are unchanged.

### Changed (home)

- **Breaking:** `home::identity_in` and `home::chosen_method_in` take a `coqui_peer::storage::Storage` in place of a directory, so a program can keep its home in its own database or key store. For a directory as before, pass `&Folder::at(dir)` (`coqui_peer::storage::Folder`, coqui-peer's feature `folder`); the files are the same byte for byte. `home::identity(path, method)` and `home::store(path)` still take a path, and a folder made before keeps its identities and every peer.
- **Breaking:** a home's record that cannot be read or written is `cabuya::Error::Io`, the storage's own error unchanged, where it was text in `Error::Identity`.
- `home::store` no longer makes the store's directories: nothing is read or written until the store is used, so a directory that cannot be used is an error of the calls that need it.
- **Breaking:** the home's environment variable is `AGENTIC_PEER_HOME` (was `COQUI_AGENTIC_PEER_HOME`) and its default directory is `agentic-peer` (was `coqui-agentic-peer`). Nothing reads the old name or folder: move an existing folder, or set the variable to it.

### Added

- `pair-accept` says `listening on ADDR` on standard error once it is bound, as `serve` does, so `--listen` with port 0
  tells which port it got.
- `home::identity_in(dir, method)` and `home::chosen_method_in(dir)`: the identity of a home at any directory, with the choice of method `identity` makes for this user's, and the method it records. A program that keeps its own home folder no longer copies that choice.
- `coqui-acp-bridge` moved here from `Boriken-Dev/coqui-acp`: the same crate (stdio ACP agent on the network under a proven peer), now beside the `agentic-peer` it depends on, which it takes by path.

### Removed

- **Breaking:** the link code moved to [`coqui-link`](https://github.com/Boriken-Dev/coqui-link), the same wire (its vectors and an interoperability test with this library's earlier revision prove it) with no agent in it. `mux`, `auth`, `pairing`, `link`, `peers` and `forward` are gone from this crate, with the Dart and JavaScript stream bindings and `vectors/mux.json`; import `coqui_link::{mux, auth, pairing, link, peers, forward}` (features `sealed` and `forward`), `coqui_link::Error` and, for the bindings, the `coqui_link` Dart package and `coqui-link` JavaScript package. Nothing is re-exported here. `home`, `discovery`, `companion` and `mcp_offer` stay and build on it.
- **Breaking:** `Error` has one variant, `Discovery`, which only `discovery` and `companion` return. `Channel`, `Proof`, `Identity` and `OtherMethod` are `coqui_link::Error`'s, which `home` returns, and `PeerStore` methods answer.

### Changed

- Built on coqui-peer `5df8fa7f`, coqui-peer-tls `54284147`, coqui-peer-webcrypto `e96bb073`, cabuya `958a0b4f`, coqui-transport `c8b38297`, coqui-transport-web `796ef0bb` and coqui-net-acl `c8e7f7c1`, each named by revision, so one copy of each builds beside the rest of the family and a workspace needs no `[patch.crates-io]` line for them.
- `mdns-sd` 0.23 (was 0.21), the version Bohío builds, so a program holding both builds one copy.
- A pinned certificate outside its dates is refused with the date (coqui-peer-tls): a caller matching rustls's
  `CertificateError` sees `ExpiredContext` or `NotValidYetContext` where it saw `Expired` or `NotValidYet`.
- `mcp_offer`: an offer whose shim command is not absolute is refused, which the documentation already required.
- **Breaking:** the link library is renamed from `coqui-link` to `cabuya` (`cabuya::` in Rust, repository `Boriken-Dev/cabuya`); this crate depends on it under the new name, and the link's pairing marker is `cabuya/pairing/1`.

- `discovery`: a descriptor folder is believed only when its owner is this user or root as well as not writable by group or others (Unix), so a folder another user owns is reported `SharedWithOthers` and not read. On Windows only the default folder is believed; one named by `COQUI_ACP_DESCRIPTORS` is `NotChecked`, where every folder was before.

- **Breaking:** `companion::install` takes a `Registration` (the host's name, description, program, extensions, browsers and where its manifest is kept), `uninstall` takes the name, and `HOST_NAME` is gone: the program that registers a native host names it and is the program the browser starts. `companion::installed` lists where a name is registered, `Registration::profile` registers in a browser started with `--user-data-dir`, and `read_message_up_to` takes a longer message than a question.
- **Breaking:** the channel crate is `coqui-transport` (`coqui_transport::{Channel, Failure}`), replacing `coqui-web-channel` (pinned at `1283116`, the revision `coqui-peer`'s `coqui-transport` feature and `coqui-transport-web` use, so a program has one `Channel` type). The trait moved unchanged; the WebTransport and WebSocket channels are `coqui-transport-web`'s.

- **Breaking:** the peer family is on `coqui-builder`. `NonDefault` is `coqui_builder::NonDefault` (the crate takes `coqui-builder` as a dependency), so a setting's `value` and `default` are `Shown` values that print as `bool(false)` or `Duration(5s)` rather than plain text.
- **Breaking:** `ProofBuilder` is no longer `Clone`; the builders of `coqui-peer-noise` and `coqui-peer-webcrypto` it holds are not, so a caller that cloned one builds again from its inputs.
- **Breaking: a weakened setting is a non-default setting.** `Proof::weakened` is `non_defaults`, returning coqui-builder's
  `NonDefault { setting, value, default }`; the old method is gone; nothing keeps an alias before a release without a pre-release tag.
- **Breaking:** `discovery::read_descriptors` returns `Descriptors { candidates, directory }`, where `directory` is a
  `DirectoryCheck` (`Private`, `SharedWithOthers`, `NotChecked`), instead of printing 'descriptors ignored' to standard
  error. `discover` prints nothing either; `discover_report` returns the same finding and the reason the link could not be
  searched. A library prints nothing: the application shows the finding.

### Added

- `mcp_offer::handler_once`: `handler` for exactly one shim connection per offer. When the shim that showed the token ends, the stream is closed in order and the port and token file go with it, so a host whose MCP server keeps state does not hand one connection's to the next; `handler` still lets an agent start its server again on the same offer.
- The Noise method (`coqui-peer-noise`) beside WebCrypto, chosen per endpoint and never negotiated: `auth::Method`, `auth::Identity`, `auth::Proof`, `auth::Trust` and `auth::Session` hold either, `Sealed` takes a session of either, and `pairing` pairs by PIN under the identity's method. A peer of the other method is refused with an error naming both.
- `Method::record_length`: the record a message becomes under each method, for sizing a channel's limit.
- `home::identity_path(method)`, `home::identity_file` and `home::methods`: each method's identity has its own file, `identity` for WebCrypto as before and `identity-noise` for Noise.
- `discovery`: a record and a descriptor name their `method`, and `Candidate::method` reads it; one that names none is WebCrypto's.
- `Proof::builder(identity)` with `responders`, `initiators`, `key_limit` and `rekey`, each method's own setting with its default, and `Proof::non_defaults`.

### Changed

- `home` records the method a home proves by in `method`: the one named last, or the first identity's. A program naming none uses it, so a home holding an identity of each method after moving to Noise keeps working.
- `Method::record_length` is the longest record at any key limit the sender runs, counting a change of key before each Noise part.
- `ProofBuilder::build` answers a `Result`: `max_message` is refused under Noise, which has no such limit, and `rekey(true)` under WebCrypto.
- `Advertisement` names `Method::DEFAULT` unless told otherwise.
- An identity file that cannot be written says why, with the system's error.
- A responder refusing a peer of the other method answers `Error::OtherMethod`, so a host can say so rather than offer to accept the key.
- A new identity is Noise's unless a method is named (`Method::DEFAULT`). An existing identity keeps its method: a WebCrypto home stays WebCrypto, and its paired peers keep working, until a person makes a Noise identity (`home::identity(None, Some(Method::Noise))`) and pairs again under it, since a key of one method is never the other's.
- `auth::read_identity` answers an `auth::Identity` of whichever method the file's key is, and `auth::create_identity` takes the method.
- `home::identity` takes the method: without one it keeps the identity this user has, and refuses to pick when they have one of each.
- `pairing::respond` and `pairing::join` take an `auth::Identity`. A pairing refusal says which: a wrong PIN, an expired one, a mode not offered.
- `prove` and `prove_out` take any `coqui_peer::Method`, and a refused first message that shows the other method says so.

### Removed

- `auth::RECORD_OVERHEAD`: a Noise record grows with its message, so `Method::record_length` replaces it.

- `Stream::finished_by_peer`, `LinkStream::finished_by_peer`, and `finishedByPeer` in JavaScript and Dart: whether the peer sent `finish`, since a receive answers `None` for a close in order as well.
- `mcp_offer`: `mcp-offer/1`, a peer serving its own MCP tools to a program here, through a stdio shim and a loopback port with a token that last as long as the stream.
- `forward`: `tcp/1`, one TCP connection per stream in either direction, with each target its own grant, refused before anything connects.
- `Services::with_admission` and `serve_with`, and `LinkStream` in `Handler`, so a service can half-close and say why a stream ended.

- `mux`: named streams inside one link, with credit per stream, metadata on open, a distinct cause for every end, and an optional heartbeat, in Rust, Dart and JavaScript, on one set of vectors.
- `home`: one identity and one trust store per user, shared by every program and capability, and only a default.
- `peers`: claims and grants per peer behind a `PeerStore` trait, with audit events. `link`: serving a link under them, failing closed, with a capability document saying what a peer may open and which process it is talking to.
- `auth`, `pairing`, `discovery` and `companion`, from `coqui-acp-bridge`.

### Fixed

- `mux`: streams opened at once from several threads are opened in id order, so a lower id no longer follows a higher one and ends the peer's link; the same in JavaScript and Dart. An `open` whose frame could not be sent leaves no stream behind.
- `mcp_offer`: the relay polls a non-blocking socket instead of using a read timeout, which can fail on Windows as data arrives and read as the connection ending; a partial write goes on where it stopped.
