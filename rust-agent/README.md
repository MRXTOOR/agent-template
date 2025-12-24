# Rust Agent

Agent сервер для выполнения команд на Linux системе.

## Установка

```bash
cd rust-agent
cargo build --release
```

## Запуск

```bash
./target/release/rust-agent
```

По умолчанию слушает на `0.0.0.0:8080`.

## Использование

Агент принимает JSON команды через TCP и выполняет их от имени указанного процесса (если указан PID).

