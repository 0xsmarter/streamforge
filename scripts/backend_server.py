#!/usr/bin/env python3
"""
Simple HTTP Backend Server for StreamForge Load Balancer Testing

This script creates a simple HTTP server that responds to requests
and provides health check endpoints for testing the load balancer.
"""

import http.server
import socketserver
import json
import sys
import time
import argparse
import threading
from datetime import datetime

class BackendServer:
    def __init__(self, port, server_id):
        self.port = port
        self.server_id = server_id
        self.start_time = datetime.now()
        self.request_count = 0
        self.is_healthy = True

    def create_handler(self):
        class Handler(http.server.SimpleHTTPRequestHandler):
            def __init__(self, *args, **kwargs):
                self.backend_server = self.server.backend_server
                super().__init__(*args, **kwargs)

            def log_message(self, format, *args):
                # Custom logging to show which backend server handled the request
                print(f"[Backend-{self.backend_server.server_id}] {self.address_string()} - {format % args}")

            def do_GET(self):
                self.backend_server.request_count += 1

                if self.path == '/health':
                    self.handle_health_check()
                elif self.path == '/metrics':
                    self.handle_metrics()
                elif self.path == '/status':
                    self.handle_status()
                else:
                    self.handle_default_request()

            def handle_health_check(self):
                """Health check endpoint for load balancer"""
                if self.backend_server.is_healthy:
                    self.send_response(200)
                    self.send_header('Content-type', 'application/json')
                    self.end_headers()
                    response = {
                        "status": "healthy",
                        "server_id": self.backend_server.server_id,
                        "timestamp": datetime.now().isoformat(),
                        "uptime": str(datetime.now() - self.backend_server.start_time)
                    }
                    self.wfile.write(json.dumps(response, indent=2).encode())
                else:
                    self.send_response(503)
                    self.send_header('Content-type', 'application/json')
                    self.end_headers()
                    self.wfile.write(b'{"status": "unhealthy"}')

            def handle_metrics(self):
                """Metrics endpoint"""
                self.send_response(200)
                self.send_header('Content-type', 'application/json')
                self.end_headers()
                response = {
                    "server_id": self.backend_server.server_id,
                    "requests_handled": self.backend_server.request_count,
                    "uptime_seconds": (datetime.now() - self.backend_server.start_time).total_seconds(),
                    "status": "running"
                }
                self.wfile.write(json.dumps(response, indent=2).encode())

            def handle_status(self):
                """Status endpoint"""
                self.send_response(200)
                self.send_header('Content-type', 'text/html')
                self.end_headers()
                html = f"""
                <html>
                <head><title>Backend Server {self.backend_server.server_id}</title></head>
                <body>
                    <h1>Backend Server {self.backend_server.server_id}</h1>
                    <p><strong>Status:</strong> Running</p>
                    <p><strong>Port:</strong> {self.backend_server.port}</p>
                    <p><strong>Requests Handled:</strong> {self.backend_server.request_count}</p>
                    <p><strong>Uptime:</strong> {datetime.now() - self.backend_server.start_time}</p>
                    <p><strong>Timestamp:</strong> {datetime.now().isoformat()}</p>

                    <h2>Available Endpoints:</h2>
                    <ul>
                        <li><a href="/health">/health</a> - Health check</li>
                        <li><a href="/metrics">/metrics</a> - Metrics</li>
                        <li><a href="/status">/status</a> - Server status</li>
                    </ul>
                </body>
                </html>
                """
                self.wfile.write(html.encode())

            def handle_default_request(self):
                """Default request handler"""
                self.send_response(200)
                self.send_header('Content-type', 'application/json')
                self.end_headers()

                # Add a small delay to simulate processing time
                time.sleep(0.1)

                response = {
                    "message": f"Hello from Backend Server {self.backend_server.server_id}",
                    "server_id": self.backend_server.server_id,
                    "port": self.backend_server.port,
                    "request_count": self.backend_server.request_count,
                    "timestamp": datetime.now().isoformat(),
                    "load_balancer_test": "This response came through StreamForge load balancer!"
                }

                self.wfile.write(json.dumps(response, indent=2).encode())

        return Handler

    def start(self):
        """Start the backend server"""
        handler = self.create_handler()

        with socketserver.TCPServer(("", self.port), handler) as httpd:
            # Store reference to backend server in the handler
            httpd.backend_server = self

            print(f"🚀 Backend Server {self.server_id} started on port {self.port}")
            print(f"📍 Health check: http://localhost:{self.port}/health")
            print(f"📊 Metrics: http://localhost:{self.port}/metrics")
            print(f"📋 Status: http://localhost:{self.port}/status")
            print(f"🌐 Test endpoint: http://localhost:{self.port}/")
            print("-" * 50)

            try:
                httpd.serve_forever()
            except KeyboardInterrupt:
                print(f"\n🛑 Backend Server {self.server_id} stopped")
                sys.exit(0)

def main():
    parser = argparse.ArgumentParser(description='Start a backend server for StreamForge testing')
    parser.add_argument('--port', type=int, default=3000, help='Port to run the server on (default: 3000)')
    parser.add_argument('--id', type=str, default='1', help='Server ID for identification (default: 1)')

    args = parser.parse_args()

    # Start the backend server
    server = BackendServer(args.port, args.id)
    server.start()

if __name__ == '__main__':
    main()
```
</tool_response>
