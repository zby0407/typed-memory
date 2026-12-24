import json
import pathlib
import sys
import unittest
from datetime import date

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent.parent))
from checker import check

ROOT = pathlib.Path(__file__).resolve().parent.parent


def load(name):
    return json.loads((ROOT / "examples" / name).read_text(encoding="utf-8"))


class TestChecker(unittest.TestCase):
    def test_good_examples_pass(self):
        self.assertEqual(check(load("good.json"), today=date(2026, 1, 1)), [])

    def test_bad_examples_fail_with_six_errors(self):
        errors = check(load("bad.json"), today=date(2026, 1, 1))
        self.assertEqual(len(errors), 6, errors)

    def test_expired_but_active_is_rejected(self):
        entries = [{
            "id": "x", "kind": "preference", "claim": "old policy",
            "source": "document", "scope": "policy", "status": "active",
            "valid_until": "2020-01-01",
        }]
        self.assertTrue(any("expired" in e for e in check(entries, today=date(2026, 1, 1))))

    def test_supersession_requires_old_entry_to_yield(self):
        entries = [
            {"id": "old", "kind": "fact", "claim": "v1", "source": "document",
             "scope": "s", "status": "active"},
            {"id": "new", "kind": "fact", "claim": "v2", "source": "document",
             "scope": "s", "status": "active", "supersedes": "old"},
        ]
        self.assertTrue(any("&mut Truth" in e for e in check(entries)))


if __name__ == "__main__":
    unittest.main()
