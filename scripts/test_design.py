"""Developer workshop checks. Run with python scripts/test_design.py."""
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

import design


class Drafts(unittest.TestCase):
    def setUp(self):
        self.book = design.library_at()
        self.house = self.book["houses.json"][0]

    def test_one_page_changes_and_stale_save_cannot_overwrite_it(self):
        with TemporaryDirectory() as sub:
            folder = Path(sub)
            for file, pages in self.book.items():
                source = design.LIBRARY / file
                content = design.pages_text(pages)
                self.assertEqual(source.read_text(encoding="utf-8"), content)
                (folder / file).write_text(content, encoding="utf-8")
            draft = dict(self.house, name="Workshop test")
            updated, file = design.replace_page(self.book, draft)
            self.assertEqual(updated[file][:-1], self.book[file])
            design.save_source(self.book, updated, file, folder)
            with self.assertRaisesRegex(ValueError, "changed on disk"):
                design.save_source(self.book, self.book, file, folder)
            self.assertEqual(design.library_at(folder), updated)

    def test_doors_and_stairs(self):
        col = (self.house["ground"][0].index("E") + 1) % len(self.house["ground"][0])
        draft = design.paint(self.house, "ground", col, 0, "E")
        self.assertEqual(draft["ground"][0].count("E"), 1)
        self.assertEqual(draft["ground"][0][col], "E")
        self.assertNotEqual(self.house["ground"][0], draft["ground"][0])
        with self.assertRaisesRegex(ValueError, "street"):
            design.paint(draft, "upper", 1, 0, "E")
        moved = design.paint(draft, "upper", 0, 1, "S")
        cleared = design.paint(moved, "ground", 0, 1, "J")
        for level in ("ground", "upper"):
            self.assertEqual(moved[level][1][0], "S")
            self.assertNotEqual(cleared[level][1][0], "S")

    def test_validate_exact_draft_without_writing(self):
        self.assertEqual(design.review(self.book)["checked"], sum(map(len, self.book.values())))
        draft = design.paint(self.house, "ground", self.house["ground"][0].index("E"), 0, "B")
        updated, _ = design.replace_page(self.book, draft)
        with self.assertRaisesRegex(ValueError, "expected one E"):
            design.review(updated)
        self.assertEqual(design.library_at(), self.book)


if __name__ == "__main__":
    unittest.main()
