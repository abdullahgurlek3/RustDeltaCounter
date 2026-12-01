import java.io.*;
import java.net.Socket;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;

public class Client {
    public static void main(String[] args) throws IOException {
        String host = args.length > 0 ? args[0] : "127.0.0.1";
        int port = args.length > 1 ? Integer.parseInt(args[1]) : 7001;
        try (Socket sock = new Socket(host, port)) {
            OutputStream out = sock.getOutputStream();
            InputStream in = sock.getInputStream();
            out.write(0x01); // +1 (1 byte)
            ByteBuffer add = ByteBuffer.allocate(9).order(ByteOrder.LITTLE_ENDIAN);
            add.put((byte) 0x02).putLong(42L);
            out.write(add.array()); // +42 (9 bytes)
            out.write(0x00); // read total (1 byte)
            byte[] resp = in.readNBytes(8);
            long val = ByteBuffer.wrap(resp).order(ByteOrder.LITTLE_ENDIAN).getLong();
            System.out.println("Cluster count: " + val);
        }
    }
}
