import unittest
from conformance import embedded, finding


class AdapterTests(unittest.TestCase):
    def test_valid_embedded_cases(self):
        spec = "```odoc-case xyz123 document\ncontent\n.\n```\n"
        self.assertEqual(list(embedded(spec, {})), [("xyz123", b"content\n", [])])
        skeleton = '<main id="odoc-content"></main>'
        spec = "```odoc-case xyz124 splice base content\nExample\n.\n```\n"
        self.assertEqual(list(embedded(spec, {"base": skeleton})),
                         [("xyz124", b'<main id="odoc-content">\nExample\n</main>', [])])

    def test_coordinates_are_positive_integers(self):
        for key in ["line", "column"]:
            for invalid in (True, 1.0, 0, -1, "1", None):
                data = dict(code="BUDGET", line=1, column=1, severity="warning")
                data[key] = invalid
                with self.assertRaises(ValueError):
                    finding(data)


if __name__ == "__main__":
    unittest.main()
