import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

API = Path(__file__).resolve().parent


class OperationTests(unittest.TestCase):
    def test_reviewed_fields(self):
        rows = [json.loads(line) for line in (API / "operations.jsonl").read_text().splitlines()]
        for row in rows:
            self.assertNotIn("hide", row, row["command"])
            self.assertNotIn("masked-secret", row["marks"])
        by_name = {r["command"]: r for r in rows}
        self.assertIn("takes-secret=code", by_name["auth keys exchange"]["marks"])
        self.assertIn("gives-secret=data.id", by_name["auth keys code"]["marks"])
        self.assertNotIn("refuses", by_name["keys create"]["note"])

    def test_missing_reviewed_fields_are_reported(self):
        spec = {"openapi": "3.1.0", "info": {"title": "OpenRouter API"}, "components": {"schemas": {}},
                "servers": [{"url": "/api/v1"}], "paths": {"/example": {"post": {"responses": {"204": {}}}}}}
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder)
            (path / "openapi.json").write_text(json.dumps(spec))
            (path / "guides.json").write_text('{"paths": {}, "headers": [], "no_command": {}}')
            (path / "review.tsv").write_text("POST\t/example\texample\twrite\tnone\t"
                                             "takes-secret=input,gives-secret=output\t-\t-\n")
            result = subprocess.run([sys.executable, "-I", API / "operations.py", "openapi.json",
                                     "guides.json", "review.tsv", "operations.jsonl", "ENDPOINTS.md"],
                                    cwd=path, capture_output=True, text=True, timeout=10)
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        for mark in ("takes-secret=input", "gives-secret=output"):
            self.assertIn(f"no such field: POST /example {mark}", result.stderr)

    def test_specific_routes_keep_their_own_methods(self):
        unknown = [
            "DELETE /api/v1/files/usage",
            "PATCH /api/v1/routing/shadow-rules/targets",
            "DELETE /api/v1/routing/shadow-rules/targets",
            "PUT /api/v1/vault/interns/example/secrets/copy",
        ]
        with tempfile.TemporaryDirectory() as folder:
            docs = Path(folder) / "llms-full.txt"
            docs.write_text("# OpenRouter\nSource: https://openrouter.ai/docs/api-reference\n"
                            "DELETE /api/v1/files/example\n**POST** `/api/v1/models/count`\n"
                            + "\n".join(unknown))
            result = subprocess.run([sys.executable, "-I", API / "search.py", API / "operations.jsonl",
                                     API / "guides.json", docs], capture_output=True, text=True, timeout=10)
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        for route in [*unknown, "POST /api/v1/models/count"]:
            self.assertIn(f"Unreviewed write, check guides.json and review.tsv: {route}", result.stdout)
        self.assertNotIn("files/example", result.stdout)


if __name__ == "__main__":
    unittest.main()
