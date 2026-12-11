# Welcome to the SIAR Technical Wiki

> **SIAR** (Survivable Identity & Autonomous Routing) is an offline-first, zero-infrastructure communication and autonomous routing platform built in pure Rust (`rustc 1.91`, `edition = "2021"`).
>
> Developed by Irshad Ali under Irshad Lab, SIAR provides multi-transport peer-to-peer messaging over `iroh` QUIC, delay-tolerant store-carry-forward routing, sovereign cryptographic identity (Ed25519 + OpenMLS), pure-Rust `stoolap` encrypted local storage, and a native Slint desktop client backed by a headless daemon runtime.

> [!NOTE]
> ### 🛠️ PROJECT STATUS: DEVELOPER PREVIEW
>
> * **Workspace Scope:** **49 domain crates** under `crates/` plus **6 application targets** under `apps/` (`daemon`, `cli`, `desktop`, `emergency-node`, `root-ceremony`, `android` JNI glue) and `xtask` automation.
> * **Core Stack (`Cargo.toml`):** `iroh 1.0.3` (QUIC/P2P), `stoolap 0.4.2` (pure-Rust embedded SQL), `ed25519-dalek` / `x25519-dalek` / `chacha20poly1305` / `argon2` / `blake3` / `blsful`, `slint 1.16.1` (desktop UI), `postcard` / `ron`, and `tokio`.
> * **Security Advisory:** This is a developer preview under active development. Independent third-party security audits are pending—avoid relying on it for life-critical operational deployments.

---

## 🧭 Wiki Sitemap (26 Chapters across 6 Parts)

```mermaid
mindmap
  root((SIAR Technical Wiki))
    Part I: Identity & Cryptography
      01. System Overview & Workspace
      02. Multi-Device Identity & Trust
      03. Cryptographic Engine & MLS
    Part II: Mesh Routing & DTN
      04. Autonomous Routing & Policy
      05. Proximity & Hardware Transports
      06. DTN Store-Carry-Forward
      07. Battery Scheduling & Emergency SOS
    Part III: Local Storage & Media
      08. Offline Event Log & Stoolap SQL
      09. Robust Merkle Blob Storage
      10. Crash Recovery & Backups
      11. Realtime Audio DSP & Media
    Part IV: UI/UX & Client Shells
      12. Cross-Platform Client Shells
      13. Messaging Timeline & Composer
      14. Contacts, Groups & Security Center
      15. Nearby Discovery & Pairing
      16. Notifications & Presence
      17. Local Knowledge & Search
      25. Design Tokens & Layouts
      26. UI Quality Gates
    Part V: Extensibility & Field Ops
      18. Protocol Extensions
      19. Headless Daemons & Runtime
      20. C-ABI FFI & Native Bindings
      21. Testing, Fuzzing & Diagnostics
      22. Developer & Getting Started
      23. Off-Grid Survival Guide
    Part VI: Benchmarks
      24. System Comparison & Benchmarks
```

---

## 📚 Documentation Index

### 🔐 Part I: Core Architecture, Identity & Cryptography
* **[[01-System-Overview-and-Architecture]]**: Workspace crate taxonomy, implemented tech stack (`iroh`, `stoolap`, `slint`), and current implementation status.
* **[[02-Multi-Device-Identity-and-Trust]]**: Ed25519 root keys, delegated device certificates, SAS pairing, and monotonic identity audit logs (`siar-identity-multidevice`, `siar-identity-audit-recorder`).
* **[[03-Cryptographic-Engine-and-Key-Management]]**: AEAD (`ChaCha20-Poly1305`), OpenMLS (RFC 9420) pairwise & group ratcheting, FROST threshold root ceremonies, and memory zeroization (`siar-crypto`, `siar-crypto-mls`, `siar-crypto-advanced`).

### 🌐 Part II: Mesh Networking, DTN & Proximity
* **[[04-Autonomous-Routing-and-Policy-Engine]]**: Multi-metric candidate scoring, hysteresis, and route selection (`siar-routing-policy`, `siar-connectivity`).
* **[[05-Proximity-and-Hardware-Transports]]**: Transport traits and driver crates for BLE, Bluetooth Classic, Wi-Fi Direct, and Wi-Fi Aware (`siar-transport*`).
* **[[06-Delay-Tolerant-Networking-and-Bundle-Forwarding]]**: Custody receipts, Spray-and-Wait forwarding, and encounter sessions (`siar-dtn-bundle`, `siar-dtn-bundle-service`).
* **[[07-Battery-Aware-Scheduling-and-Emergency-Mesh]]**: Battery/thermal scheduling (`siar-power`) and 5-tier emergency priority queuing (`siar-emergency`, `siar-emergency-service`).

### 💾 Part III: Storage Engine, Event Log & Media Pipeline
* **[[08-Offline-Event-Log-and-Outbox-Engine]]**: Pure-Rust `stoolap` encrypted SQL persistence (`siar-storage`) and append-only event log with HLC & cursors (`siar-event-log`).
* **[[09-Robust-Blob-Storage-and-Chunk-Transfers]]**: Content-addressed BLAKE3 Merkle DAG chunking and QUIC file transfer (`siar-blob-manifest`, `siar-files`, `siar-file-transfer-service`).
* **[[10-Crash-Recovery-and-Data-Portability]]**: WAL recovery, startup consistency repair, and Argon2id + XChaCha20-Poly1305 encrypted backups (`siar-crash-recovery`, `siar-startup-recovery`, `siar-backup`).
* **[[11-Realtime-Audio-Video-Calling-Architecture]]**: Pure-Rust audio DSP front-end (`siar-media-audio` with sonora AEC/AGC, RNNoise NS, rubato resampling, drift estimation), image processing (`siar-media-image`), and planned call/video crates (`siar-calls`, `siar-media-av1`, `siar-media-android`).

### 🖥️ Part IV: UI/UX State, Client Frontends & Mobile Runtimes
* **[[12-Cross-Platform-Client-Architecture]]**: Native Slint 1.16.1 desktop shell (`apps/desktop`, `siar-ui-slint`), platform-agnostic state machines (`siar-ui-state`, `siar-ui-model`, `siar-ui-sync`), and Android JNI glue (`apps/android`).
* **[[13-Messaging-Timeline-Composer-and-Inbox]]**: Conversation list, message timeline, composer, and `siar-messaging` integration.
* **[[14-Contacts-Groups-and-Security-Center]]**: Contact trust verification, MLS group membership, and Security Center models.
* **[[15-Nearby-Discovery-and-Out-of-Band-Pairing]]**: Device linking codes, QR/NFC out-of-band pairing flows, and safety numbers.
* **[[16-Notifications-Presence-and-Background-Lifecycle]]**: Desktop notification sink, delivery status ticks, and daemon event subscriptions.
* **[[17-Local-Knowledge-Retrieval-and-Search]]**: Planned local search and indexing architecture.
* **[[25-Design-System-Tokens-and-Responsive-Layouts]]**: Slint theme tokens, typography, and adaptive layout structure.
* **[[26-UI-UX-Performance-Testing-and-Quality-Gates]]**: UI state verification, error/offline states, and rendering budgets.

### 🛠️ Part V: Extensibility, Operations & Guides
* **[[18-Protocol-Extensions-and-WASM-Plugins]]**: Extensible protocol engine (`siar-protocol-ext`), two-phase capability negotiation (`siar-capability`), and planned WASM plugin architecture.
* **[[19-Headless-Daemons-and-Embedded-Nodes]]**: Headless daemon (`apps/daemon`, `siar-runtime`), emergency relay node (`apps/emergency-node`), and remote admin (`siar-admin`).
* **[[20-C-ABI-FFI-and-Native-Language-Bindings]]**: Planned C-ABI FFI layer and existing Android JNI bridges (`apps/android/rust-jni-glue`, `apps/android/messaging-jni`).
* **[[21-Testing-Fuzzing-and-Network-Diagnostics]]**: In-memory virtual radio mesh simulator (`siar-testkit`), property tests (`proptest`), and fuzzing targets (`fuzz/`).
* **[[22-Getting-Started-and-Developer-Guide]]**: Building the workspace, running `siar-daemon`, `siar` CLI, `siar-desktop`, and `xtask` commands.
* **[[23-Off-Grid-Survival-and-Field-Operations-Guide]]**: Operating SIAR in disconnected and emergency environments.

### 📊 Part VI: Evaluation & Benchmarks
* **[[24-System-Comparison-and-Benchmarking]]**: Architectural comparison against centralized, IP-P2P, and offline-mesh systems.

---

## 🚀 Key Architectural Pillars (Implemented)

| Pillar | Architectural Principle | Implementation in `siar` |
| :--- | :--- | :--- |
| **1. Autonomous Survivability** | Zero dependency on central servers, phone numbers, or cloud registries. | `siar-routing-policy`, `siar-connectivity`, `siar-dtn-bundle` |
| **2. Sovereign Identity** | Ed25519 root keys, delegated device certificates, and OpenMLS (RFC 9420) ratcheting. | `siar-identity-multidevice`, `siar-crypto`, `siar-crypto-mls` |
| **3. Local-First Pure-Rust Storage** | Embedded `stoolap` SQL with base64-encoded AEAD ciphertext, BLAKE3 blobs, and crash recovery. | `siar-storage`, `siar-event-log`, `siar-blob-manifest`, `siar-crash-recovery` |
| **4. Delay-Tolerant Dissemination** | Store-carry-forward bundles with custody receipts, power gating, and 5-tier emergency QoS. | `siar-dtn-bundle`, `siar-power`, `siar-emergency` |
| **5. Daemon + Slint Desktop Shell** | Headless daemon owning DB, keys, and `iroh` QUIC networking; thin Slint 1.16.1 IPC client. | `apps/daemon`, `apps/cli`, `apps/desktop`, `siar-runtime`, `siar-ui-slint` |
| **6. Pure-Rust Audio DSP** | Lock-free audio front-end with sonora AEC/AGC, RNNoise NS, rubato resampling, and drift estimation. | `siar-media-audio` |
