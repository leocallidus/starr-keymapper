import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname } from "node:path";
import { base } from "./config.mjs";
const types = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript",
  ".css": "text/css",
  ".json": "application/json",
  ".png": "image/png",
  ".webp": "image/webp",
  ".woff2": "font/woff2",
  ".svg": "image/svg+xml",
};
createServer(async (req, res) => {
  const path = new URL(req.url, "http://127.0.0.1").pathname;
  const file =
    "dist/" +
    path.slice(base.length) +
    (path.endsWith("/") ? "index.html" : "");
  try {
    if (!path.startsWith(base)) throw Error();
    const data = await readFile(file);
    res.setHeader(
      "content-type",
      types[extname(file)] || "application/octet-stream",
    );
    res.end(data);
  } catch {
    res.statusCode = 404;
    res.setHeader("content-type", types[".html"]);
    res.end(await readFile("dist/404.html"));
  }
}).listen(4981, "127.0.0.1");
