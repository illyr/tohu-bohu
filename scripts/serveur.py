# the local server (npm start): every file as it is on disk, and steady under quick reloads.
# python's http.server alone keeps a queue of 5 waiting connections and one connection per file: the game's ~60 modules at once, reloaded quickly, overflowed it and
# macOS reset the rest (ERR_CONNECTION_RESET, a black page, 02/12). Here a deep queue and kept-alive connections.
import functools, http.server, os, sys

class Fichiers(http.server.SimpleHTTPRequestHandler):
    protocol_version = "HTTP/1.1"  # one connection serves many files

    def end_headers(self):
        self.send_header("Cache-Control", "no-store")  # a cached old module breaks the imports
        super().end_headers()

    def log_message(self, *args):
        pass

class Serveur(http.server.ThreadingHTTPServer):
    request_queue_size = 256
    daemon_threads = True

racine = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
port = int(sys.argv[1]) if len(sys.argv) > 1 else 8000
print(f"http://localhost:{port}/maquettes/monde.html", flush=True)
Serveur(("", port), functools.partial(Fichiers, directory=racine)).serve_forever()
