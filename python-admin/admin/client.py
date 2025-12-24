import json
import socket
from typing import Optional, List
from pydantic import BaseModel, Field


class CommandRequest(BaseModel):
    command: str = Field(..., description="Command to execute")
    args: List[str] = Field(default_factory=list, description="Command arguments")
    process_id: Optional[int] = Field(None, description="Process ID to run command as")


class CommandResponse(BaseModel):
    success: bool = Field(..., description="Whether command succeeded")
    stdout: str = Field(default="", description="Standard output")
    stderr: str = Field(default="", description="Standard error")
    exit_code: Optional[int] = Field(None, description="Exit code")
    error: Optional[str] = Field(None, description="Error message if any")


class AgentClient:
    def __init__(self, host: str = "localhost", port: int = 8080, timeout: float = 30.0):
        self.host: str = host
        self.port: int = port
        self.timeout: float = timeout
        self._socket: Optional[socket.socket] = None

    def connect(self) -> None:
        if self._socket is not None:
            return
        
        try:
            self._socket = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
            self._socket.settimeout(self.timeout)
            self._socket.connect((self.host, self.port))
        except socket.error as e:
            self._socket = None
            raise ConnectionError(f"Failed to connect to {self.host}:{self.port}: {e}")

    def disconnect(self) -> None:
        if self._socket is not None:
            self._socket.close()
            self._socket = None

    def execute_command(
        self,
        command: str,
        args: Optional[List[str]] = None,
        process_id: Optional[int] = None
    ) -> CommandResponse:
        if self._socket is None:
            self.connect()
        
        request = CommandRequest(
            command=command,
            args=args or [],
            process_id=process_id
        )
        
        request_json = request.model_dump_json(exclude_none=True)
        request_bytes = request_json.encode('utf-8') + b'\n'
        
        self._socket.sendall(request_bytes)
        
        response_data = b''
        while True:
            try:
                chunk = self._socket.recv(4096)
                if not chunk:
                    raise ConnectionError("Connection closed by server")
                response_data += chunk
                if b'\n' in response_data:
                    break
            except socket.timeout:
                raise TimeoutError("Timeout waiting for response from server")
            except socket.error as e:
                raise ConnectionError(f"Socket error: {e}")
        
        try:
            response_str = response_data.decode('utf-8').strip()
            response_dict = json.loads(response_str)
            return CommandResponse(**response_dict)
        except json.JSONDecodeError as e:
            raise ValueError(f"Invalid JSON response: {e}")
        except UnicodeDecodeError as e:
            raise ValueError(f"Invalid UTF-8 response: {e}")

    def __enter__(self):
        self.connect()
        return self

    def __exit__(self, exc_type, exc_val, exc_tb):
        self.disconnect()

