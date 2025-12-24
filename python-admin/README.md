# Python Admin

Python клиент для управления Rust агентом.

## Установка

```bash
cd python-admin
pip install -e .
```

Или установка зависимостей:

```bash
pip install -r requirements.txt
```

## Использование

### CLI

```bash
agent-admin --host localhost --port 8080 ls -la
agent-admin --pid 1234 --host localhost --port 8080 whoami
```

### Python API

```python
from admin import AgentClient

with AgentClient(host="localhost", port=8080) as client:
    response = client.execute_command("ls", args=["-la"], process_id=1234)
    print(response.stdout)
```

