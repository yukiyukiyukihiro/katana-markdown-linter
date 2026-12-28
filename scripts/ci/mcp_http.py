"""Local HTTP checks for the remote MCP smoke test."""
import http.client
import socket


def find_port() -> int:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as sock:
        sock.bind(("127.0.0.1", 0))
        return int(sock.getsockname()[1])


def assert_body_timeout(port: int, endpoint: str, token: str) -> None:
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=8)
    try:
        connection.putrequest("POST", endpoint)
        connection.putheader("Authorization", f"Bearer {token}")
        connection.putheader("Content-Length", "4")
        connection.endheaders(b"{")
        response = connection.getresponse()
        if response.status != 408:
            raise AssertionError(f"incomplete request body returned {response.status}")
    finally:
        connection.close()
