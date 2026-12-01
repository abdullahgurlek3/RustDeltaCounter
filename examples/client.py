import socket, struct, sys

host = sys.argv[1] if len(sys.argv) > 1 else "127.0.0.1"
port = int(sys.argv[2]) if len(sys.argv) > 2 else 7001

with socket.create_connection((host, port)) as s:
    s.sendall(b"\x01")                       # +1 (1 byte)
    s.sendall(struct.pack("<BQ", 0x02, 42))  # +42 (9 bytes)
    s.sendall(b"\x00")                       # read total (1 byte)
    val = struct.unpack("<Q", s.recv(8))[0]
    print("Cluster count:", val)
