import argparse
import sys
from typing import List, Optional
from .client import AgentClient, CommandResponse


class AdminCLI:
    def __init__(self, host: str = "localhost", port: int = 8080):
        self.client = AgentClient(host=host, port=port)

    def run_command(
        self,
        command: str,
        args: Optional[List[str]] = None,
        process_id: Optional[int] = None
    ) -> CommandResponse:
        with self.client:
            response = self.client.execute_command(
                command=command,
                args=args or [],
                process_id=process_id
            )
        return response

    def print_response(self, response: CommandResponse) -> None:
        if response.success:
            print("SUCCESS")
            if response.stdout:
                print("STDOUT:")
                print(response.stdout)
            if response.exit_code is not None:
                print(f"Exit code: {response.exit_code}")
        else:
            print("FAILED")
            if response.stderr:
                print("STDERR:")
                print(response.stderr)
            if response.error:
                print(f"Error: {response.error}")
            if response.exit_code is not None:
                print(f"Exit code: {response.exit_code}")


def main():
    parser = argparse.ArgumentParser(description="Agent Admin CLI")
    parser.add_argument("--host", default="localhost", help="Agent host")
    parser.add_argument("--port", type=int, default=8080, help="Agent port")
    parser.add_argument("--pid", type=int, help="Process ID to run command as")
    parser.add_argument("command", help="Command to execute")
    parser.add_argument("args", nargs="*", help="Command arguments")
    
    args = parser.parse_args()
    
    cli = AdminCLI(host=args.host, port=args.port)
    response = cli.run_command(
        command=args.command,
        args=args.args,
        process_id=args.pid
    )
    
    cli.print_response(response)
    
    sys.exit(0 if response.success else 1)


if __name__ == "__main__":
    main()

