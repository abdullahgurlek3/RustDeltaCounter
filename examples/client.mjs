import net from "node:net";

const host = process.argv[2] || "127.0.0.1";
const port = Number(process.argv[3] || 7001);

const sock = net.createConnection({ host, port }, () => {
  sock.write(Buffer.from([0x01])); // +1 (1 byte)
  const add = Buffer.alloc(9);
  add[0] = 0x02;
  add.writeBigUInt64LE(42n, 1);
  sock.write(add);                 // +42 (9 bytes)
  sock.write(Buffer.from([0x00])); // read total (1 byte)
});

sock.once("data", (buf) => {
  console.log("Cluster count:", buf.readBigUInt64LE(0).toString());
  sock.end();
});
