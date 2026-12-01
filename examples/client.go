package main

import (
	"encoding/binary"
	"fmt"
	"io"
	"net"
	"os"
)

func main() {
	addr := "127.0.0.1:7001"
	if len(os.Args) > 1 {
		addr = os.Args[1]
	}
	conn, err := net.Dial("tcp", addr)
	if err != nil {
		panic(err)
	}
	defer conn.Close()

	conn.Write([]byte{0x01}) // +1 (1 byte)
	var add [9]byte
	add[0] = 0x02
	binary.LittleEndian.PutUint64(add[1:], 42)
	conn.Write(add[:])       // +42 (9 bytes)
	conn.Write([]byte{0x00}) // read total (1 byte)

	var resp [8]byte
	if _, err := io.ReadFull(conn, resp[:]); err != nil {
		panic(err)
	}
	fmt.Println("Cluster count:", binary.LittleEndian.Uint64(resp[:]))
}
