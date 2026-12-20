"""Serve the Studio fixture on loopback with extensionless public routes."""
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[2] / ".build/wisp-vgpu/studio"


class Preview(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=ROOT, **kwargs)

    def do_GET(self):
        path = urlsplit(self.path).path
        if path == "/auth/options":
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.end_headers()
            self.wfile.write(b'{"signedIn":false}')
            return
        if path != "/" and not Path(path).suffix:
            self.path = path.rstrip("/") + ".html"
        super().do_GET()

    def list_directory(self, path):
        self.send_error(404)


if __name__ == "__main__":
    if not (ROOT / "orbit/guide-vgpu.js").is_file():
        raise SystemExit("Run the experiment build first")
    with ThreadingHTTPServer(("127.0.0.1", 0), Preview) as httpd:
        print(f"http://127.0.0.1:{httpd.server_port}/", flush=True)
        httpd.serve_forever()
