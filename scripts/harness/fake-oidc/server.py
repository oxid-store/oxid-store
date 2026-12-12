#!/usr/bin/env python3
"""A tiny local OpenID Connect provider for the harness. Python 3 standard library plus the
`openssl` command (for the RSA key and the RS256 signature). Not for anything but tests.

  server.py --port PORT --dir DIR      DIR holds the generated key (mode 700 folder made by up.sh)

Endpoints: /.well-known/openid-configuration, /authorize (approves at once, as the chosen test
user), /token, /jwks. Control for scenarios (no authentication: it listens on 127.0.0.1 only):

  POST /_control  {"email", "email_verified", "sub", "name", "nonce": "ok"|"bad",
                   "expect_client_id", "expect_client_secret"}   what the next sign-ins look like
  GET  /_state    {"token_requests", "last_pkce_ok", "last_client_ok"}   what the core sent
"""
import argparse
import base64
import hashlib
import json
import os
import subprocess
import sys
import threading
import time
import secrets
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qs, urlencode, urlparse


def b64(data: bytes) -> str:
    return base64.urlsafe_b64encode(data).rstrip(b"=").decode()


def run(cmd, data=None):
    return subprocess.run(cmd, input=data, check=True, capture_output=True).stdout


class Provider:
    def __init__(self, base, workdir):
        self.base = base
        self.key = os.path.join(workdir, "oidc-key.pem")
        run(["openssl", "genrsa", "-out", self.key, "2048"])
        os.chmod(self.key, 0o600)
        modulus = run(["openssl", "rsa", "-in", self.key, "-noout", "-modulus"]).decode().strip().split("=")[1]
        self.jwk = {
            "kty": "RSA", "kid": "fake-1", "use": "sig", "alg": "RS256",
            "n": b64(bytes.fromhex(modulus)), "e": "AQAB",
        }
        self.lock = threading.Lock()
        self.codes = {}
        self.user = {"email": "test@example.com", "email_verified": True, "sub": "fake-sub-1", "name": "Test User", "nonce": "ok"}
        self.expect = {}
        self.token_requests = 0
        self.last_pkce_ok = None
        self.last_client_ok = None

    def sign(self, claims):
        header = b64(json.dumps({"alg": "RS256", "kid": self.jwk["kid"], "typ": "JWT"}).encode())
        body = b64(json.dumps(claims).encode())
        signature = run(["openssl", "dgst", "-sha256", "-sign", self.key], f"{header}.{body}".encode())
        return f"{header}.{body}.{b64(signature)}"


def make_handler(provider):
    class Handler(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.0"

        def log_message(self, *args):  # nothing is logged: requests carry codes and secrets
            pass

        def send_json(self, status, payload):
            data = json.dumps(payload).encode()
            self.send_response(status)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)

        def read_body(self):
            return self.rfile.read(int(self.headers.get("Content-Length") or 0)).decode()

        def do_GET(self):
            url = urlparse(self.path)
            query = {k: v[0] for k, v in parse_qs(url.query).items()}
            if url.path == "/.well-known/openid-configuration":
                self.send_json(200, {
                    "issuer": provider.base,
                    "authorization_endpoint": provider.base + "/authorize",
                    "token_endpoint": provider.base + "/token",
                    "jwks_uri": provider.base + "/jwks",
                    "response_types_supported": ["code"],
                    "id_token_signing_alg_values_supported": ["RS256"],
                    "code_challenge_methods_supported": ["S256"],
                })
            elif url.path == "/jwks":
                self.send_json(200, {"keys": [provider.jwk]})
            elif url.path == "/_state":
                with provider.lock:
                    self.send_json(200, {
                        "token_requests": provider.token_requests,
                        "last_pkce_ok": provider.last_pkce_ok,
                        "last_client_ok": provider.last_client_ok,
                    })
            elif url.path == "/authorize":
                self.authorize(query)
            else:
                self.send_json(404, {"error": "not_found"})

        def authorize(self, q):
            redirect = q.get("redirect_uri", "")
            if q.get("response_type") != "code" or q.get("code_challenge_method") != "S256" \
                    or not q.get("code_challenge") or not q.get("nonce") or not q.get("state") or not redirect:
                self.send_json(400, {"error": "invalid_request"})
                return
            code = secrets.token_urlsafe(24)
            with provider.lock:
                provider.codes[code] = {
                    "nonce": q["nonce"], "challenge": q["code_challenge"], "redirect_uri": redirect,
                    "client_id": q.get("client_id", ""), "user": dict(provider.user), "at": time.time(),
                }
            self.send_response(302)
            self.send_header("Location", redirect + ("&" if "?" in redirect else "?") + urlencode({"code": code, "state": q["state"]}))
            self.send_header("Content-Length", "0")
            self.end_headers()

        def do_POST(self):
            url = urlparse(self.path)
            raw = self.read_body()
            if url.path == "/_control":
                data = json.loads(raw or "{}")
                with provider.lock:
                    for key in ("email", "email_verified", "sub", "name", "nonce"):
                        if key in data:
                            provider.user[key] = data[key]
                    for key in ("expect_client_id", "expect_client_secret"):
                        if key in data:
                            provider.expect[key] = data[key]
                self.send_json(200, {"ok": True})
            elif url.path == "/token":
                self.token({k: v[0] for k, v in parse_qs(raw).items()})
            else:
                self.send_json(404, {"error": "not_found"})

        def token(self, f):
            with provider.lock:
                provider.token_requests += 1
                entry = provider.codes.pop(f.get("code", ""), None)
                expect = dict(provider.expect)
            if f.get("grant_type") != "authorization_code" or entry is None or f.get("redirect_uri") != entry["redirect_uri"]:
                self.send_json(400, {"error": "invalid_grant"})
                return
            digest = b64(hashlib.sha256(f.get("code_verifier", "").encode()).digest())
            pkce_ok = secrets.compare_digest(digest, entry["challenge"])
            client_ok = f.get("client_id") == entry["client_id"] \
                and ("expect_client_id" not in expect or f.get("client_id") == expect["expect_client_id"]) \
                and ("expect_client_secret" not in expect or secrets.compare_digest(f.get("client_secret", ""), expect["expect_client_secret"]))
            with provider.lock:
                provider.last_pkce_ok = pkce_ok
                provider.last_client_ok = client_ok
            if not pkce_ok:
                self.send_json(400, {"error": "invalid_grant"})
                return
            if not client_ok:
                self.send_json(401, {"error": "invalid_client"})
                return
            user, now = entry["user"], int(time.time())
            claims = {
                "iss": provider.base, "aud": entry["client_id"], "sub": user["sub"], "iat": now, "exp": now + 600,
                "nonce": entry["nonce"] if user["nonce"] == "ok" else "not-the-nonce",
                "email": user["email"], "email_verified": user["email_verified"], "name": user["name"],
            }
            self.send_json(200, {"access_token": "fake-access", "token_type": "Bearer", "expires_in": 600, "id_token": provider.sign(claims)})

    return Handler


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--port", type=int, required=True)
    parser.add_argument("--dir", required=True)
    args = parser.parse_args()
    provider = Provider(f"http://127.0.0.1:{args.port}", args.dir)
    server = ThreadingHTTPServer(("127.0.0.1", args.port), make_handler(provider))
    print(f"fake-oidc listening on {provider.base}", flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        sys.exit(0)


if __name__ == "__main__":
    main()
