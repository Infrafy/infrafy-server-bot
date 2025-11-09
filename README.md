# Infrafy Agent

Rust-based agent for automated server deployment and management through WebSocket connection with the Infrafy backend.

## Overview

Infrafy Agent is a lightweight, high-performance agent that runs on user servers and executes deployment commands received via WebSocket connection. It provides secure, isolated execution of Docker Compose deployments, Git operations, and system commands.

## Features

- 🔌 **WebSocket Communication**: Real-time bidirectional communication with backend
- 🐳 **Docker Management**: Full Docker Compose support with container management
- 📦 **Git Operations**: Clone, pull, and manage Git repositories with SSH support
- 🔒 **Security**: Path validation, command sanitization, and process isolation
- 📊 **Monitoring**: System metrics collection and heartbeat reporting
- 🔄 **Auto-reconnect**: Automatic reconnection with exponential backoff
- ⚡ **Async**: Built on Tokio for high-performance async operations

## Requirements

- Rust 1.70+ (2021 edition)
- Docker Engine with Docker Compose v2
- Git 2.0+
- Linux/macOS (Windows support planned)

## Installation

### From Source

```bash
# Clone the repository
git clone <repository-url>
cd infrafy-server-bot

# Build the project
cargo build --release

# The binary will be in target/release/infrafy-agent
```

### Using Installation Script

```bash
# Run the installation script (to be implemented)
./scripts/install.sh
```

## Configuration

### Environment Variables

Copy `.env.example` to `.env` and configure:

```bash
cp .env.example .env
```

Key configuration options:

- `INFRAFY_AGENT_SERVER_ID`: Unique server identifier
- `INFRAFY_AGENT_BACKEND_URL`: WebSocket URL of the backend
- `INFRAFY_AGENT_TOKEN`: JWT authentication token
- `INFRAFY_AGENT_WORKSPACE`: Directory for deployments
- `INFRAFY_AGENT_LOG_LEVEL`: Logging level (trace, debug, info, warn, error)

See `.env.example` for all available options.

### Configuration File

Alternatively, create `config/config.json`:

```json
{
  "server_id": "550e8400-e29b-41d4-a716-446655440000",
  "backend_url": "wss://api.infrafy.com/ws/agent",
  "token": "your_jwt_token",
  "workspace": "/opt/infrafy/workspace",
  "heartbeat_interval": 30,
  "log_level": "info",
  "docker": {
    "socket": "/var/run/docker.sock",
    "timeout": 300
  },
  "git": {
    "default_branch": "main",
    "timeout": 300
  }
}
```

Environment variables take precedence over the configuration file.

## Usage

### Running the Agent

```bash
# Development mode
cargo run

# Production mode (release build)
./target/release/infrafy-agent
```

### As a Systemd Service

```bash
# Install systemd service (to be implemented)
sudo ./scripts/install.sh

# Start the service
sudo systemctl start infrafy-agent

# Enable on boot
sudo systemctl enable infrafy-agent

# Check status
sudo systemctl status infrafy-agent

# View logs
sudo journalctl -u infrafy-agent -f
```

## Supported Commands

The agent supports the following commands:

- `deploy` - Full deployment workflow (clone repo, create docker-compose, start containers)
- `clone_repo` - Clone a Git repository
- `update_repo` - Update an existing repository
- `docker_compose` - Execute docker-compose commands (up, down, pull, restart, logs)
- `execute_command` - Execute a system command
- `execute_script` - Execute a script (bash, sh, python, etc.)
- `get_status` - Get status of containers
- `get_logs` - Get logs from containers
- `get_resources` - Get system resource usage
- `cancel_command` - Cancel a running command
- `cleanup` - Clean up resources and containers

## Project Structure

```
infrafy-agent/
├── Cargo.toml              # Project dependencies
├── src/
│   ├── main.rs            # Entry point
│   ├── config/            # Configuration management
│   ├── websocket/         # WebSocket client
│   ├── command/           # Command handling
│   ├── managers/          # Resource managers (Docker, Git, FS, Process)
│   ├── services/          # Services (Logger, Metrics, Heartbeat)
│   ├── error/             # Error types
│   └── utils/             # Utilities
├── tests/                 # Tests
├── config/               # Configuration files
└── scripts/               # Build and installation scripts
```

## Development

### Building

```bash
# Debug build
cargo build

# Release build
cargo build --release
```

### Testing

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_name

# Integration tests (requires Docker)
cargo test --test integration
```

### Code Formatting

```bash
# Format code
cargo fmt

# Check formatting
cargo fmt --check
```

### Linting

```bash
# Run clippy
cargo clippy

# Run clippy with all warnings
cargo clippy -- -W clippy::all
```

## Architecture

See detailed architecture documentation in [`docs/rust-bot-architecture/`](docs/rust-bot-architecture/README.md).

Key components:

- **WebSocket Client**: Manages connection, reconnection, and message handling
- **Command Handler**: Routes and executes commands
- **Managers**: Docker, Git, FileSystem, and Process managers
- **Services**: Logging, metrics collection, and heartbeat

## Security

- All file system operations are restricted to the workspace directory
- Command validation prevents dangerous operations
- Process isolation for executed commands
- SSH key handling with proper permissions
- Path validation prevents directory traversal attacks

## Troubleshooting

### Connection Issues

- Verify `INFRAFY_AGENT_BACKEND_URL` is correct
- Check network connectivity
- Verify token is valid and not expired

### Docker Issues

- Ensure Docker daemon is running
- Verify Docker socket path (`/var/run/docker.sock`)
- Check Docker Compose version: `docker compose version`

### Permission Issues

- Ensure agent has access to Docker socket (usually requires `docker` group)
- Verify workspace directory permissions
- Check SSH key permissions (should be 600)

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Ensure all tests pass
6. Submit a pull request

## License

MIT License - see [LICENSE](LICENSE) file for details.

## Status

🚧 **Under Active Development**

This project is currently in development. See [`docs/rust-bot-architecture/tasks.md`](docs/rust-bot-architecture/tasks.md) for implementation progress.

