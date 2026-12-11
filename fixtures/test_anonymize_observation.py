import json
import unittest

from anonymize_observation import anonymize


class ObservationAnonymization(unittest.TestCase):
    def test_redacts_strings_and_keeps_parent_and_public_label(self):
        private = "private-user@example.test"
        rect = {"x": -10, "y": 2, "w": 20, "h": 9}
        base = {
            "window": 0, "role": "edit", "name": private, "stable_id": private,
            "native_kind": private, "value": private, "rect": rect,
            "enabled": True, "offscreen": False, "focused": False,
            "selected": False, "password": False, "toggled": None,
        }
        source = {
            "epoch": 5,
            "windows": [{
                "title": private, "app": f"C:/Users/{private}/editor.exe", "rect": rect,
                "monitor": 1, "foreground": True, "unreadable": False,
            }],
            "elements": [
                dict(base, id=1, parent=None),
                dict(base, id=2, parent=1),
                dict(base, id=3, parent=2, name="Open"),
                dict(base, id=4, parent=1, name="Open", password=True),
                dict(base, id=5, parent=1, name="Omit"),
            ],
            "quality": "good",
            "unexpected": private,
        }

        result = anonymize(source, {"Open": "Открыть"}, [3, 4])
        first, second, public, password = result["elements"]
        serialized = json.dumps(result, ensure_ascii=False)
        self.assertNotIn(private, serialized)
        self.assertNotIn("Omit", serialized)
        self.assertEqual(second["name"], first["name"])
        self.assertEqual(public["parent"], second["id"])
        self.assertEqual(public["name"], "Открыть")
        self.assertNotEqual(password["name"], public["name"])
        self.assertIsNone(password["value"])
        self.assertEqual(password["rect"], rect)


if __name__ == "__main__":
    unittest.main()
