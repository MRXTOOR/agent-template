from admin import AgentClient

def main():
    client = AgentClient(host="localhost", port=8080)
    
    with client:
        response = client.execute_command("echo", args=["Hello", "World"])
        print(f"Success: {response.success}")
        print(f"Output: {response.stdout}")
        
        response = client.execute_command("ls", args=["-la"], process_id=None)
        print(f"Success: {response.success}")
        print(f"Output: {response.stdout}")

if __name__ == "__main__":
    main()

