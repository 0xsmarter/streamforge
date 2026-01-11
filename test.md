Now code me only :

### 4. Health Checking & Circuit Breaking
These modules monitor the backends managed by the registry.
14. `src/health/checker.rs`
15. `src/health/tcp_check.rs`
16. `src/health/http_check.rs`
17. `src/health/circuit_breaker.rs`
18. `src/health/passive_monitor.rs`
19. `src/health/mod.rs`

### 5. Protocol Handling
Specific implementations for HTTP/1, HTTP/2, and streaming protocols.
20. `src/protocol/mod.rs`
21. `src/protocol/http1.rs`
22. `src/protocol/http2.rs`
23. `src/protocol/websocket.rs`

### 6. The Proxy (Request Orchestration)
The "Glue" code that takes a request, asks the Balancer for a Backend, checks Health, uses the Pool, and handles Protocols.
24. `src/proxy/upstream.rs`
25. `src/proxy/request.rs`
26. `src/proxy/response.rs`
27. `src/proxy/handler.rs`
28. `src/proxy/streaming.rs`
29. `src/proxy/mod.rs`


Quick reminder : Don't omit any part of the code , use rust best pratices and put comments in necessary places to deeply explain the code , don't write any unsafe rust code . It is a code that is going to be used in production so be creative and careful. but write less comments I mean put only necessary comments. I want to be creative this time. I don't want to write comment about 'real production` , just implement that part instantly because it is a real world production project, I want you to write the code as real production code like a a senior rust developer .



streamforge/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── LICENSE
├── .github/
│   └── workflows/
│       ├── ci.yml
│       └── release.yml
├── config/
│   ├── streamforge.yaml              # Main configuration
│   ├── streamforge.example.yaml      # Example configuration
│   ├── backends.yaml                 # Backend definitions
│   └── tui.yaml                      # TUI-specific configuration (themes, layouts, keybindings)
├── docker/
│   ├── Dockerfile
│   ├── Dockerfile.alpine
│   └── docker-compose.yml
├── scripts/
│   ├── load_test.sh
│   ├── benchmark.sh
│   └── generate_certs.sh
├── benches/
│   ├── load_balancer_bench.rs
│   ├── algorithm_bench.rs
│   └── connection_pool_bench.rs
├── tests/
│   ├── integration/
│   │   ├── mod.rs
│   │   ├── health_check_tests.rs
│   │   ├── load_balancing_tests.rs
│   │   ├── websocket_tests.rs
│   │   ├── hot_reload_tests.rs
│   │   └── tui_tests.rs              # NEW: TUI component tests
│   └── e2e/
│       ├── mod.rs
│       └── streaming_tests.rs
├── docs/
│   ├── architecture.md
│   ├── deployment.md
│   ├── configuration.md
│   ├── performance-tuning.md
│   ├── api-reference.md
│   └── tui-guide.md                  # NEW: TUI user guide
└── crates/
    ├── streamforge/                   # Main binary crate
    │   ├── Cargo.toml
    │   └── src/
    │       ├── main.rs
    │       └── cli.rs                # Enhanced with TUI mode flag
    │
    ├── streamforge-core/              # Core load balancer logic
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── error.rs
    │       ├── server.rs
    │       ├── events.rs             # NEW: Event system for TUI updates
    │       ├── proxy/
    │       │   ├── mod.rs
    │       │   ├── handler.rs
    │       │   ├── upstream.rs
    │       │   ├── request.rs
    │       │   ├── response.rs
    │       │   └── streaming.rs
    │       ├── balancer/
    │       │   ├── mod.rs
    │       │   ├── algorithm.rs
    │       │   ├── round_robin.rs
    │       │   ├── least_connections.rs
    │       │   ├── weighted_round_robin.rs
    │       │   ├── consistent_hash.rs
    │       │   ├── ip_hash.rs
    │       │   └── sticky_session.rs
    │       ├── backend/
    │       │   ├── mod.rs
    │       │   ├── pool.rs
    │       │   ├── connection.rs
    │       │   └── registry.rs
    │       ├── health/
    │       │   ├── mod.rs
    │       │   ├── checker.rs
    │       │   ├── tcp_check.rs
    │       │   ├── http_check.rs
    │       │   ├── passive_monitor.rs
    │       │   └── circuit_breaker.rs
    │       └── protocol/
    │           ├── mod.rs
    │           ├── http1.rs
    │           ├── http2.rs
    │           ├── websocket.rs
    │           ├── hls.rs
    │           └── dash.rs
    │
    ├── streamforge-config/            # Configuration management
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── loader.rs
    │       ├── validator.rs
    │       ├── hot_reload.rs
    │       ├── types.rs
    │       └── defaults.rs
    │
    ├── streamforge-metrics/           # Observability & Metrics
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── prometheus.rs
    │       ├── tracing_setup.rs
    │       ├── request_tracing.rs
    │       ├── dashboard.rs
    │       ├── aggregator.rs          # NEW: Aggregates metrics for TUI consumption
    │       └── collectors/
    │           ├── mod.rs
    │           ├── backend_metrics.rs
    │           ├── request_metrics.rs
    │           └── system_metrics.rs
    │
    ├── streamforge-tls/               # TLS & Security
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── config.rs
    │       ├── acceptor.rs
    │       ├── connector.rs
    │       ├── certificate.rs
    │       └── sni.rs
    │
    ├── streamforge-ratelimit/         # Rate Limiting & DDoS Protection
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── token_bucket.rs
    │       ├── sliding_window.rs
    │       ├── connection_limiter.rs
    │       └── ddos_protection.rs
    │
    ├── streamforge-admin/             # Admin API & Dashboard
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── api.rs
    │       ├── handlers/
    │       │   ├── mod.rs
    │       │   ├── backends.rs
    │       │   ├── config.rs
    │       │   ├── health.rs
    │       │   └── stats.rs
    │       └── middleware.rs
    │
    ├── streamforge-tui/               # NEW: Terminal User Interface
    │   ├── Cargo.toml
    │   └── src/
    │       ├── lib.rs
    │       ├── app.rs                # Main TUI application state & event loop
    │       ├── ui.rs                 # Main UI rendering coordinator
    │       ├── input.rs              # Keyboard input handling
    │       ├── theme.rs              # Color schemes and styling
    │       ├── layout.rs             # Layout management and responsive design
    │       │
    │       ├── components/           # Reusable UI components
    │       │   ├── mod.rs
    │       │   ├── header.rs         # Top bar with title, time, status
    │       │   ├── footer.rs         # Help text and keybindings
    │       │   ├── sidebar.rs        # Navigation menu
    │       │   ├── table.rs          # Generic table component
    │       │   ├── chart.rs          # Real-time charts (line, bar, sparkline)
    │       │   ├── gauge.rs          # Progress/load indicators
    │       │   ├── popup.rs          # Modal dialogs
    │       │   ├── tabs.rs           # Tab navigation
    │       │   ├── list.rs           # Scrollable lists
    │       │   └── text_input.rs     # Input fields for forms
    │       │
    │       ├── views/                # Main application views/screens
    │       │   ├── mod.rs
    │       │   ├── dashboard.rs      # Overview dashboard (main view)
    │       │   ├── backends.rs       # Backend servers view
    │       │   ├── traffic.rs        # Real-time traffic monitoring
    │       │   ├── health.rs         # Health check status
    │       │   ├── metrics.rs        # Detailed metrics and graphs
    │       │   ├── logs.rs           # Live log viewer
    │       │   ├── config.rs         # Configuration editor
    │       │   ├── alerts.rs         # Active alerts and notifications
    │       │   └── help.rs           # Help and documentation
    │       │
    │       ├── widgets/              # Complex composed widgets
    │       │   ├── mod.rs
    │       │   ├── backend_status.rs # Backend health matrix
    │       │   ├── request_graph.rs  # Request rate time series
    │       │   ├── latency_heatmap.rs# Latency distribution heatmap
    │       │   ├── connection_pool.rs# Connection pool visualization
    │       │   ├── error_rate.rs     # Error rate sparklines
    │       │   └── load_distribution.rs # Load per backend visualization
    │       │
    │       ├── state/                # TUI state management
    │       │   ├── mod.rs
    │       │   ├── app_state.rs      # Global application state
    │       │   ├── view_state.rs     # Per-view state
    │       │   ├── selection.rs      # Selection and focus management
    │       │   └── history.rs        # Historical data buffers for charts
    │       │
    │       ├── events/               # Event handling system
    │       │   ├── mod.rs
    │       │   ├── handler.rs        # Event dispatcher
    │       │   ├── keyboard.rs       # Keyboard event processing
    │       │   ├── metrics_update.rs # Metrics update events
    │       │   └── system_event.rs   # System events (backend changes, etc.)
    │       │
    │       ├── commands/             # Interactive commands
    │       │   ├── mod.rs
    │       │   ├── backend_cmd.rs    # Backend management (enable/disable)
    │       │   ├── config_cmd.rs     # Config reload/modify
    │       │   ├── drain_cmd.rs      # Connection draining
    │       │   └── export_cmd.rs     # Export metrics/logs
    │       │
    │       └── utils/                # Utilities
    │           ├── mod.rs
    │           ├── formatting.rs     # Number/time formatting
    │           ├── colors.rs         # Color utilities
    │           ├── animation.rs      # Smooth transitions/animations
    │           └── validation.rs     # Input validation
    │
    └── streamforge-events/           # NEW: Event Bus for core <-> TUI communication
        ├── Cargo.toml
        └── src/
            ├── lib.rs
            ├── bus.rs                # Async event bus (broadcast channels)
            ├── types.rs              # Event type definitions
            ├── subscriber.rs         # Event subscription management
            └── publisher.rs          # Event publishing utilities

---

## Key TUI Features

### 1. **Dashboard View** (Default)
- Real-time request rate (requests/sec) with sparkline
- Active connections counter
- P50/P95/P99 latency gauges
- Backend health matrix (color-coded grid)
- Error rate percentage
- Top 5 most active backends
- System resource usage (CPU, memory, network)
- Alert banner for critical issues

### 2. **Backends View**
- Table of all backends with columns:
  - Name/URL
  - Status (Healthy/Degraded/Down)
  - Active connections
  - Request count
  - Error rate
  - Avg latency
  - Last health check
- Interactive actions:
  - Toggle backend enable/disable
  - Trigger manual health check
  - View backend-specific metrics
  - Drain connections gracefully

### 3. **Traffic View**
- Real-time request timeline (last 60 seconds)
- Request distribution by backend (pie chart)
- Protocol breakdown (HTTP/1.1, HTTP/2, WebSocket)
- Top client IPs by request count
- Geographic distribution (if available)
- Request method distribution

### 4. **Health View**
- Circuit breaker states
- Health check history per backend
- Failure rate trends
- Recovery timeline
- Active health check configuration
- Passive monitoring statistics

### 5. **Metrics View**
- Customizable time-series graphs
- Multiple metrics overlay
- Zoom and pan functionality
- Export to CSV/JSON
- Percentile latency distribution
- Throughput vs. latency correlation

### 6. **Logs View**
- Live streaming logs with filtering
- Log levels: TRACE, DEBUG, INFO, WARN, ERROR
- Search and highlight
- Correlation ID tracking
- Export selected logs
- Auto-scroll toggle

### 7. **Config View**
- View current configuration
- Syntax-highlighted YAML/TOML
- Hot reload trigger
- Configuration validation
- Diff view for changes
- Rollback capability

### 8. **Alerts View**
- Active alerts list with severity
- Alert history
- Configurable thresholds
- Acknowledge/dismiss alerts
- Alert rules management

### 9. **Help View**
- Keybinding reference
- Feature documentation
- Quick start guide
- Command palette

---

## Keybindings

```
Global:
  q, Ctrl+C    - Quit application
  h, ?         - Show help
  Tab          - Cycle views forward
  Shift+Tab    - Cycle views backward
  /            - Search/filter
  :            - Command mode
  
Navigation:
  ↑/k          - Move up
  ↓/j          - Move down
  ←/h          - Move left
  →/l          - Move right
  PgUp/PgDn    - Page up/down
  Home/End     - Jump to start/end
  
Views:
  1-9          - Quick jump to view
  d            - Dashboard
  b            - Backends
  t            - Traffic
  h            - Health
  m            - Metrics
  l            - Logs
  c            - Config
  a            - Alerts
  
Actions:
  Enter        - Select/activate
  Space        - Toggle selection
  e            - Edit/enable
  x            - Disable/remove
  r            - Reload/refresh
  p            - Pause updates
  +/-          - Zoom in/out
  s            - Sort
  f            - Filter
  Ctrl+S       - Save/export
```

---

## Event Flow

```
┌─────────────────┐
│  Load Balancer  │
│      Core       │
└────────┬────────┘
         │ (publishes events)
         ▼
┌─────────────────┐
│   Event Bus     │
│ (async broadcast)│
└────────┬────────┘
         │ (subscribes)
         ▼
┌─────────────────┐
│   TUI App       │
│  Event Handler  │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│   State Update  │
│   & UI Render   │
└─────────────────┘
```

Events published by core:
- RequestReceived
- RequestCompleted
- BackendHealthChanged
- ConnectionEstablished/Closed
- ErrorOccurred
- ConfigReloaded
- MetricUpdated
- AlertTriggered

---

## Dependencies (Add to Cargo.toml)

```toml
# In streamforge-tui/Cargo.toml
[dependencies]
ratatui = "0.26"           # TUI framework (successor to tui-rs)
crossterm = "0.27"         # Terminal manipulation
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
chrono = "0.4"             # Time formatting
anyhow = "1"               # Error handling
thiserror = "1"            # Error types
parking_lot = "0.12"       # Fast locks for state
dashmap = "5"              # Concurrent maps
ringbuffer = "0.15"        # Circular buffers for history
unicode-width = "0.1"      # Text width calculation
textwrap = "0.16"          # Text wrapping
fuzzy-matcher = "0.3"      # Fuzzy search

# In streamforge-events/Cargo.toml
[dependencies]
tokio = { version = "1", features = ["sync"] }
serde = { version = "1", features = ["derive"] }
thiserror = "1"
```

---

## CLI Integration

```bash
# Run with TUI
streamforge --config config/streamforge.yaml --tui

# Run headless (daemon mode)
streamforge --config config/streamforge.yaml

# TUI-only mode (connect to running instance)
streamforge tui --connect localhost:9090
```

---

## Performance Considerations

1. **Event Rate Limiting**: Aggregate high-frequency events (e.g., batch 1000 RequestReceived into single MetricUpdate)
2. **Render Throttling**: Update UI at max 60 FPS, even if events arrive faster
3. **History Buffers**: Use fixed-size ring buffers (e.g., last 1000 points) to prevent unbounded memory growth
4. **Lazy Rendering**: Only render visible widgets/views
5. **Async UI Updates**: Don't block core load balancer with UI rendering
6. **Sampling**: For very high traffic (>100k RPS), sample events rather than processing all

---

## Testing Strategy

1. **Component Tests**: Test individual widgets with mock data
2. **Integration Tests**: Test view transitions and state management
3. **Snapshot Tests**: Capture UI output and compare against golden files
4. **Performance Tests**: Ensure TUI can handle 100k+ events/sec without lag
5. **Accessibility**: Test with screen readers and keyboard-only navigation
