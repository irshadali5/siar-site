# 01 — System Overview & Architecture

> **Source Workspace:** [`github.com/irshadlab/siar`](https://github.com/irshadlab/siar) (`Cargo.toml`, `crates/`, `apps/`, `ROADMAP.md`)  
> **Companion Docs:** [`SIAR_SYSTEM_ARCHITECTURE_DESIGN_RATIONALE.md`](../SIAR_SYSTEM_ARCHITECTURE_DESIGN_RATIONALE.md), [`SIAR_SYSTEM_CAPABILITIES_AND_COMPARISON.md`](../SIAR_SYSTEM_CAPABILITIES_AND_COMPARISON.md)  
> **Key Crates:** `siar-domain`, `siar-protocol`, `siar-protocol-ext`, `siar-capability`, `siar-routing-policy`, `siar-runtime`, `siar-storage`  
> **Status:** Developer Preview (`rustc 1.91`, `edition = "2021"`, dual-licensed `MIT OR Apache-2.0`). Avoid life-critical operational deployments until formal independent security audits are complete.

---

## 1. Architectural Philosophy & The 4 Communication Paradigms

Traditional messengers (WhatsApp, Signal, Telegram) assume always-on infrastructure: centralized server clusters, public DNS, and continuous Internet access. When telecommunications infrastructure fails or is unavailable, those systems stop functioning.

**SIAR** (Survivable Identity & Autonomous Routing) is a pure-Rust, offline-first communication and autonomous routing platform designed around **Paradigm 4: A Unified Hybrid Architecture**:

```text
┌─────────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│                                     THE FOUR COMMUNICATION PARADIGMS                                            │
├───────────────────────────────────────┬─────────────────────────────────────────────────────────────────────────┤
│ PARADIGM 1: Internet-Required Non-P2P │ Centralized / Federated Cloud Silos                                     │
│ (WhatsApp, Telegram, Signal, Matrix)  │ • Relies on data centers, DNS, BGP, and ISP infrastructure.             │
│                                       │ • Unavailable during blackouts, censorship, or off-grid zones.          │
├───────────────────────────────────────┼─────────────────────────────────────────────────────────────────────────┤
│ PARADIGM 2: Internet-Required P2P     │ P2P over IP Networks (DHT / Direct UDP Hole-Punching)                   │
│ (Keet / Holepunch, Tox, Jami)         │ • Eliminates central servers over the Internet via DHT & hole punching. │
│                                       │ • Bound to IP/WAN routing; not designed for ad-hoc offline radio mesh.  │
├───────────────────────────────────────┼─────────────────────────────────────────────────────────────────────────┤
│ PARADIGM 3: Offline-Mesh / P2P-Only   │ Radio-Constrained or Network-Isolated Mesh                              │
│ (Briar, BitChat, Bridgefy, Meshtastic)│ • Operates off-grid via local Bluetooth / Wi-Fi mesh.                   │
│                                       │ • Focuses on local mesh; internet traversal is limited or external.     │
├───────────────────────────────────────┼─────────────────────────────────────────────────────────────────────────┤
│ PARADIGM 4: SIAR Post-Infrastructure  │ Unified Multi-Transport Hybrid Design                                   │
│ (Survivable Identity & Autonomous     │ • Bridges Internet (`iroh` QUIC) and local zero-infrastructure mesh.  │
│  Routing)                             │ • Dynamic transport selection across available links.                   │
│                                       │ • Delay-Tolerant Networking (DTN) Store-Carry-Forward via data mules.   │
│                                       │ • Cryptographic identity (Ed25519/OpenMLS) without phone numbers.       │
│                                       │ • Memory-safe pure-Rust workspace powering daemon, CLI, and Slint UI.   │
└───────────────────────────────────────┴─────────────────────────────────────────────────────────────────────────┘
```

### Core Invariants
1. **Zero-Infrastructure Invariant**: Operates when no central servers, DNS nodes, or Internet gateways are reachable.
2. **Cryptographic Sovereignty**: Identities are Ed25519 root keypairs owned by local devices—no phone numbers, email addresses, or central registries.
3. **Daemon-Centric Isolation**: All networking, cryptography, and storage live inside `siar-daemon` (`siar-runtime`); UI shells (`siar-desktop` via Slint) and `siar` CLI communicate over local IPC (`siar-ui-sync`).
4. **Pure-Rust Local Storage**: Persistence uses embedded `stoolap` SQL (`siar-storage`), append-only event logs (`siar-event-log`), and BLAKE3 content-addressed blobs (`siar-blob-manifest`) without C SQLite/OpenSSL dependencies in the core workspace.

---

## 2. Layered Workspace Architecture

```text
┌────────────────────────────────────────────────────────────────────────────┐
│  Presentation & Clients                                                    │
│  apps/desktop (Slint 1.16.1) · apps/cli · apps/android (JNI glue)          │
│  siar-ui-slint · siar-ui-state · siar-ui-model · siar-ui-sync              │
├────────────────────────────────────────────────────────────────────────────┤
│  Daemon Runtime & Application Services                                     │
│  apps/daemon · apps/emergency-node · apps/root-ceremony                    │
│  siar-runtime · siar-app-core · siar-messaging · siar-admin · siar-abuse   │
├────────────────────────────────────────────────────────────────────────────┤
│  Routing, DTN, Power & Transports                                          │
│  siar-routing-policy · siar-connectivity · siar-dtn-bundle(-service)       │
│  siar-power · siar-emergency(-service) · siar-transport(-ble/-wifi-*)      │
│  iroh 1.0.3 (QUIC / P2P)                                                   │
├────────────────────────────────────────────────────────────────────────────┤
│  Storage, Event Log, Blobs & Recovery                                      │
│  siar-storage (stoolap 0.4.2) · siar-event-log · siar-blob-manifest        │
│  siar-files · siar-crash-recovery · siar-startup-recovery · siar-backup    │
├────────────────────────────────────────────────────────────────────────────┤
│  Core Domain, Cryptography & Protocol                                      │
│  siar-domain · siar-crypto · siar-crypto-mls · siar-crypto-advanced        │
│  siar-identity-multidevice · siar-protocol · siar-protocol-ext             │
│  siar-capability · siar-resource-limits                                    │
└────────────────────────────────────────────────────────────────────────────┘
```

---

## 3. Current Implementation Status (`ROADMAP.md`)

The SIAR workspace tracks implementation across core crates, security, runtime, UI, and media:

| Area | Crates / Apps | Current Status |
| :--- | :--- | :--- |
| **Protocol Extensions** | `siar-protocol-ext` | **Complete** (108/108 sections) |
| **Multi-Device Identity** | `siar-identity-multidevice`, `siar-identity-audit-recorder` | **Complete** (204/204 sections; mobile platform hooks remaining) |
| **Routing Policy** | `siar-routing-policy` | **Complete** (200/200 sections) |
| **Offline Event Log** | `siar-event-log`, `siar-event-notify`, `siar-event-registry` | **Substantial** (Phases 1–8; nightly fuzzing & benchmarks open) |
| **Crash Recovery** | `siar-crash-recovery`, `siar-startup-recovery` | **Complete** (186/186 sections; runtime wiring remaining) |
| **Resource Limits** | `siar-resource-limits` | **Substantial** (~192/193; `ResourceRuntime` daemon wiring open) |
| **File & Blob Subsystem** | `siar-blob-manifest`, `siar-files`, `siar-file-transfer-service` | **Substantial** (~38 deferred sections) |
| **DTN Store-Carry-Forward** | `siar-dtn-bundle`, `siar-dtn-bundle-service` | **Active** (~105/192 sections; encounter, gates, simulation tests) |
| **Capability Negotiation** | `siar-capability` | **Active** (~131/164 sections) |
| **Power & Emergency** | `siar-power`, `siar-emergency`, `siar-emergency-service` | **Active** (`siar-power` 132 tests; mobile host producers pending) |
| **Daemon & Runtime** | `siar-runtime`, `apps/daemon`, `siar-admin` | **Active** (159 tests; IPC sync optimization & mobile hosting open) |
| **Security & E2EE** | `siar-crypto`, `siar-crypto-mls`, `siar-crypto-advanced`, `siar-abuse` | **Substantial** (OpenMLS pairwise, FROST root ceremony, abuse gate) |
| **Desktop UI (Slint)** | `apps/desktop`, `siar-ui-slint`, `siar-ui-state`, `siar-ui-model`, `siar-ui-sync` | **Active** (native Slint 1.16.1 shell over daemon IPC) |
| **Audio DSP** | `siar-media-audio` | **Active** (sonora AEC/AGC, RNNoise NS, rubato, drift estimator; not yet wired into `siar-calls`) |
| **Backup & Restore** | `siar-backup` | **Active** (CLI & daemon `ctl backup/restore`; GUI wizard pending) |
| **Calls, Video, Android UI, FFI** | `siar-calls`, `siar-media-av1`, `siar-media-android`, `apps/android`, `siar-transport-*` | **Planned / Scaffolded** (Android JNI glue exists; Compose UI, calls, and hardware radio drivers pending) |

---

## 4. Core Technology Stack (`Cargo.toml`)

| Subsystem | Crate / Library | Notes |
| :--- | :--- | :--- |
| **P2P Transport** | `iroh` (`1.0.3`) | QUIC peer-to-peer streams, relay fallback, and remote admin (`comm-admin/1`) |
| **Embedded SQL** | `stoolap` (`0.4.2`) | Pure-Rust embedded SQL engine; ciphertext stored as base64 text via `siar-storage` |
| **Cryptography** | `ed25519-dalek`, `x25519-dalek`, `chacha20poly1305`, `argon2`, `blake3` (`pure`), `blsful`, `zkryptium`, `zeroize` | Pure-Rust RustCrypto & audited-lineage primitives (no OpenSSL/C in core) |
| **Desktop UI** | `slint` (`=1.16.1`), `slint-build` | Native desktop UI compiled to machine code (`rust-version = "1.91"`) |
| **Wire & Config** | `postcard`, `serde`, `ron`, `bytes` | Compact binary wire framing and RON configuration |
| **Async & Testing** | `tokio`, `proptest`, `siar-testkit` | Multi-threaded Tokio runtime, property-based tests, and in-memory mesh simulation |

---

## 5. Workspace Crate Taxonomy (49 Domain Crates & 6 App Targets)

```text
crates/
├── [Core Domain, Identity & Advanced Cryptography]
│   ├── siar-domain                      # Core entities: AccountId, DeviceId, Ticket, SafetyFingerprint
│   ├── siar-crypto                      # Ed25519, X25519, ChaCha20-Poly1305, zeroize primitives
│   ├── siar-crypto-mls                  # IETF MLS (RFC 9420) Tree-KEM 1:1 and group E2EE engine
│   ├── siar-crypto-advanced             # FROST threshold root, hybrid signatures, BLS, BBS+ (zkryptium)
│   ├── siar-identity-multidevice        # Multi-device authority, device certs, trust store, SAS pairing
│   └── siar-identity-audit-recorder     # Monotonic append-only audit trail for identity lifecycle
├── [Protocols, Capability & Extension Engine]
│   ├── siar-protocol                    # Wire envelopes, Postcard binary codec, frame types
│   ├── siar-protocol-ext                # Extensible protocol engine: FairScheduler, BoundedQueue
│   └── siar-capability                  # Two-phase capability negotiation & codec matrices
├── [Mesh Routing, Policy & Dynamic Connectivity]
│   ├── siar-routing-policy              # Multi-metric candidate scoring, hysteresis, decide_route
│   └── siar-connectivity                # Cross-transport state engine, connection pooling & link probes
├── [Multi-Transport Physical Drivers]
│   ├── siar-transport                   # Transport manager, pooled socket multiplexer & lifecycle
│   ├── siar-transport-ble               # Bluetooth Low Energy transport driver
│   ├── siar-transport-ble-android       # Android native BLE transport driver
│   ├── siar-transport-bluetooth-classic # RFCOMM Bluetooth Classic transport
│   ├── siar-transport-wifi-direct       # Wi-Fi Direct P2P ad-hoc transport
│   └── siar-transport-wifi-aware        # Wi-Fi Aware (NAN) transport
├── [DTN, Power Scheduling & Emergency Priority]
│   ├── siar-dtn-bundle                  # Bundle framing, custody receipts & Spray-and-Wait forwarding
│   ├── siar-dtn-bundle-service          # Background daemon service orchestrating DTN bundle sync
│   ├── siar-power                       # Battery-aware scheduling, thermal classes, host telemetry
│   ├── siar-emergency                   # 5-tier priority class queuing (P0 Life-Safety to P4 Bulk)
│   └── siar-emergency-service           # Autonomous SOS beacon broadcaster & triage packet engine
├── [Storage, Blobs, Event Logging & Reliability]
│   ├── siar-storage                     # Pure-Rust Stoolap embedded SQL (Messages, Outbox, Security)
│   ├── siar-event-log                   # Append-only event log (Phases 1-8, HLC, BlobRef, cursors)
│   ├── siar-event-notify                # Internal reactive pub-sub event notification dispatcher
│   ├── siar-event-registry              # Global schema registry of system events and audit subscribers
│   ├── siar-blob-manifest               # BLAKE3 Merkle DAG blob chunking & AEAD encryption
│   ├── siar-files                       # File transfer service over QUIC (`files/1`), chunked AEAD
│   ├── siar-file-transfer-service       # Peer-assisted swarm blob chunk distribution coordinator
│   ├── siar-resource-limits             # Token-bucket backpressure, ring buffers & queue drop policies
│   ├── siar-crash-recovery              # WAL recovery, transactional checkpoints & corrupt state isolation
│   ├── siar-startup-recovery            # Cold-boot consistency verification & orphaned ticket repair
│   ├── siar-backup                      # Argon2id + XChaCha20-Poly1305 encrypted archives & restore
│   └── siar-remote-ingestion            # Ingestion gateway for external telemetry and bridge adapters
├── [Application Core, Headless Runtime & Sync]
│   ├── siar-app-core                    # Headless core message loop, device linking flow, power gating
│   ├── siar-runtime                     # Daemon supervisor, lifecycle, binary IPC, hash-chained audit log
│   ├── siar-admin                       # Remote admin over Iroh QUIC (`comm-admin/1`), 4-tier RBAC
│   ├── siar-abuse                       # Admission guard, per-peer & stranger token bucket quotas
│   ├── siar-messaging                   # MessageService, GroupService, Ticket manager, multi-node tests
│   ├── siar-ui-model                    # Headless UI state slices (`Slices`, `StateHub`)
│   ├── siar-ui-sync                     # Domain-level snapshot + delta synchronization over IPC
│   ├── siar-ui-state                    # Platform-agnostic UI state machines, Security Center models
│   └── siar-ui-slint                    # Native Slint 1.16.1 presentation shell (Theme, AppState, MainWindow)
├── [Realtime Media, Voice/Video & Hardware Codecs]
│   ├── siar-media-core                  # Media traits, raw video/audio buffers, sample clocks
│   ├── siar-media-audio                 # Audio DSP (sonora AEC/AGC, RNNoise NS, rubato, drift estimator)
│   ├── siar-media-av1                   # Desktop dav1d AV1 video decoder (desktop-only)
│   ├── siar-media-android               # Android MediaCodec hardware surface pipeline
│   ├── siar-media-image                 # Image processing, format transcoding & thumbnails
│   └── siar-calls                       # Realtime P2P media call session protocols & signaling
└── [Simulation & Test Harness]
    └── siar-testkit                     # In-memory virtual radio mesh simulator & link impairments

apps/
├── daemon/                              # Headless daemon (`siar-daemon run|ctl|unit`) owning DB, keys, networking
├── cli/                                 # Command-line client (`siar`) over daemon IPC
├── desktop/                             # Desktop GUI shell (`siar-desktop`) hosting Slint UI over IPC
├── emergency-node/                      # Headless Emergency DTN Relay & Booster Daemon
├── root-ceremony/                       # Multi-party FROST root key ceremony CLI (`siar-root`)
└── android/                             # Android native JNI bridges (`rust-jni-glue`, `messaging-jni`)
```

---

## 6. Survivability Operational Modes

| Operational Mode | Available Networks | Transport Selection | Data Delivery Mechanism |
| :--- | :--- | :--- | :--- |
| **Connected Online** | Internet Relays, LAN, Wi-Fi | `iroh` / QUIC | Direct end-to-end QUIC streams, real-time ACKs |
| **Local Tactical Mesh** | Wi-Fi Direct, Wi-Fi Aware, LAN | Direct P2P sockets | Hop-by-hop local mesh forwarding |
| **Air-Gapped / Off-Grid** | BLE GATT, Bluetooth Classic | Proximity drivers | Store-carry-forward DTN bundles with Spray-and-Wait |
