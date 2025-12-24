# Agent Template

Система управления командами через Rust агента и Python админку.

## Структура проекта

- `rust-agent/` - Rust сервер агент для выполнения команд
- `python-admin/` - Python клиент для управления агентом

## Быстрый старт

### Rust Agent

```bash
cd rust-agent
cargo build --release
./target/release/rust-agent
```

### Python Admin

```bash
cd python-admin
pip install -e .
agent-admin ls -la
```

## Требования

- Rust 1.70+
- Python 3.8+
- Linux (для выполнения команд от имени процесса)
