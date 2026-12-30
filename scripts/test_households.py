"""Negative controls for the visual and interaction checks."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

import check_households as check
import check_trace
import review_households as kit


class HouseholdChecks(unittest.TestCase):
    def setUp(self):
        self.button = {"rect": [0, 0, 100, 40], "labels": ["Buy"], "id": 13, "hint": None}
        self.text = {"text": "Buy", "rect": [8, 8, 30, 17], "clip": [8, 8, 30, 17],
                     "size": 14, "elided": False}
        self.output = {"controls": [self.button], "text": [self.text]}
        self.scene = {"scene": "04-live", "window": [200, 200], "points_per_pixel": .75,
                      "ui": self.output}

    def test_button(self):
        self.assertEqual(check.geometry(self.scene), 1)
        for changes in [{"rect": [0, 0, 100, 26]}, {"rect": [55, 56, 100, 40]},
                        {"labels": [], "hint": None}]:
            self.output["controls"] = [self.button | changes]
            with self.assertRaises(ValueError):
                check.geometry(self.scene)

    def test_handoff_includes_waits_and_requires_a_complete_warm_return(self):
        events = []
        for i, home in enumerate([1, 1, None, 1, None, 2, None, 1, 1, None]):
            wait = int(i in (0, 5))
            events.append(dict(first=2 * i, household=home, frames=2, preparing_frames=wait,
                               first_frame_ms=2, residents=2 if home else 0, residents_ready_ms=2,
                               portraits_ready_ms=2, first_live_ms=(2 + 2 * wait) if home else None,
                               incomplete_frames=0, blank_portrait_frames=0))
        with TemporaryDirectory() as tmp:
            path = Path(tmp) / "entry.csv"
            path.write_text("elapsed_ms\n" + "2\n" * 20)
            check_trace.check_crossings(path, dict(events=events))
            for field, bad in [("first_frame_ms", 0), ("preparing_frames", 2), ("first_live_ms", 2),
                               ("incomplete_frames", 1), ("blank_portrait_frames", 1),
                               ("portraits_ready_ms", 5), ("residents_ready_ms", None)]:
                with self.assertRaises(ValueError):
                    check_trace.check_crossings(path, dict(events=[events[0] | {field: bad}, *events[1:]]))

    def test_mouth_is_solid_in_the_live_camera(self):
        good = dict(bounds=[300, 225, 420, 285], pixels=6400, holes=0)
        check.mouth({"mouth": good}, (720, 720))
        for bad in [None, good | {"holes": 1}, good | {"pixels": 400},
                    good | {"pixels": 8000}, good | {"bounds": [697, 225, 817, 285]}]:
            with self.assertRaises(ValueError):
                check.mouth({"mouth": bad}, (720, 720))

    def test_selection_preserves_face_and_clothes(self):
        stats = dict(pixels=30000, changed=900, strong=62, mean=0.29)
        check.hover(self.scene | {"hover": stats})
        for bad in [None, stats | {"strong": 4000, "changed": 6100}, stats | {"mean": 7},
                    stats | {"strong": 0, "changed": 0}, stats | {"pixels": 90000}]:
            with self.assertRaises(ValueError):
                check.hover(self.scene | {"hover": bad})

    def test_collision(self):
        self.output["controls"].append(self.button | {"id": 17, "rect": [98, 0, 45, 40]})
        with self.assertRaisesRegex(ValueError, "overlapping buttons"):
            check.geometry(self.scene)
        self.output["controls"].pop()
        self.output["text"].append(self.text)
        with self.assertRaisesRegex(ValueError, "overlapping text"):
            check.geometry(self.scene)

    def test_typography(self):
        for changes in [{"elided": True}, {"size": 10}, {"clip": [8, 8, 29, 12]}]:
            self.output["text"] = [self.text | changes]
            with self.assertRaises(ValueError):
                check.geometry(self.scene)

    def test_wardrobe_coverage(self):
        def options(names, i):
            return {k: v.split()[i % len(v.split())] for k, v in names.items()}

        looks = [dict(**options(check.LOOKS, i), wearing="Casual",
                      closet=[options(check.OUTFITS, i)]) for i in range(24)]
        check.check_fittings(looks)
        for model in looks:
            model["closet"][0]["hat"] = "None"
        with self.assertRaisesRegex(ValueError, "Missing hat"):
            check.check_fittings(looks)

    def test_pairing_probes_both_eyes_in_both_cameras(self):
        def sample(size, width):
            eye = {"light": [13, 83, 130, 179], "cheek": [71, 94, 103, 112]}
            return dict(size=size, span=width, lips=[351, 450],
                        left=eye | {"eye": [321, 291]}, right=eye | {"eye": [321 + width, 291]})
        pair = dict(id="subject", live=sample(720, 66), mirror=sample(1080, 132))
        check.paired_portraits(pair, "None")
        for lens in ["Round", "Square", "None"]:
            for view in ["live", "mirror"]:
                for side in ["left", "right"]:
                    for bad in [dict(eye=[-1, 240]), dict(light=[4, 8, 13, 14]),
                                dict(light=[11, 26, 135, 189]), dict(cheek=[4, 19, 39, 45])]:
                        changed = pair[view] | {side: pair[view][side] | bad}
                        with self.assertRaises(ValueError):
                            check.paired_portraits(pair | {view: changed}, lens)
        with self.assertRaises(ValueError):
            check.paired_portraits(pair, "Sun")

    def test_movement(self):
        samples = [dict(activity=k, head=.062, angle=.132, root=.045)
                   for k in check.ACTIVITIES for _ in range(64)]
        for activity in ("snack", "drink"):
            for i in range(96):
                reach = dict(held=i * .003, focus=.01, span=1.65)
                samples.append(dict(activity=activity, head=.01, angle=.01, root=0, reach=reach))
        check.motion(samples)
        for bad in (dict(span=1.7), dict(focus=.1), dict(held=float("nan"))):
            last = samples[-1]
            with self.assertRaises(ValueError):
                check.motion(samples[:-1] + [last | {"reach": last["reach"] | bad}])
        for bad in (dict(head=.14), dict(angle=1.57), dict(root=.11), dict(head=-2.)):
            with self.assertRaises(ValueError):
                check.motion(samples[:-1] + [samples[-1] | bad])
        with self.assertRaises(ValueError):
            check.motion(samples[33:])

    def test_camera(self):
        sample = dict(id="eat-follow", head=[.01, .24, .21], seat={"id": 10},
                      target={"Item": 11}, supports=[10, 11], drawn=[10, 11],
                      visible=.96, offset=.01,
                      context={"ndc": [.2, -.12, .3], "visible": .95, "face": False, "radius": .033})
        check.framing(sample)
        for change in (dict(head=[1.02, .24, .2]), dict(visible=.74), dict(offset=.43),
                       dict(seat=None), dict(drawn=[10]), dict(drawn=[11]),
                       dict(supports=[10], drawn=[10]), dict(visible=float("nan")), dict(context=None),
                       dict(context=sample["context"] | {"visible": .78}),
                       dict(context=sample["context"] | {"radius": .005}),
                       dict(context=sample["context"] | {"ndc": [.1, -.61, .6]}),
                       dict(context=sample["context"] | {"face": True}), dict(head=[0, .84, .4])):
            with self.assertRaises(ValueError):
                check.framing(sample | change)

    def test_handoff(self):
        partner = dict(ndc=[-.42, .13, .5], visible=.98, face=True, radius=.055)
        for name, radius in (("gift-follow", .033), ("propose-follow", .019)):
            parcel = dict(ndc=[.1, -.37, .5], visible=.96, radius=radius)
            take = dict(id=name, head=[.45, .3, .21], target={"Person": 5}, seat=None,
                        supports=[], drawn=[], visible=.98, offset=.01, context=partner, offered=parcel)
            check.framing(take)
            for change in (dict(context=None), dict(context=partner | {"ndc": [.3, .83, .2]}),
                           dict(offered=None), dict(offered=parcel | {"visible": .71}),
                           dict(offered=parcel | {"ndc": [1.1, 0, .2]}),
                           dict(offered=parcel | {"radius": .01})):
                with self.assertRaises(ValueError):
                    check.framing(take | change)

    def test_cost(self):
        steps = [{"id": k, "interactions": 1} for k in sorted(check.TASKS)]
        sample = {"tasks": steps, "interactions": 80}
        check.tasks(sample)
        steps[0]["interactions"] = 3
        with self.assertRaisesRegex(ValueError, "budget"):
            check.tasks(sample)

    def test_painting_stays_in_the_same_household_and_only_sells_once(self):
        value = dict(maker=21, appraisal=24)
        sample = dict(picture="Clouds", elapsed=29, maker=21, appraisal=24, kept_balance=410,
                      sold_balance=434, wall=dict(original=value, product="Clouds", at={"level": 0}))
        check.original(sample, 21)
        for change in (dict(maker=41), dict(sold_balance=458), dict(picture="Valley"),
                       dict(wall=sample["wall"] | {"at": None}), dict(elapsed=0)):
            with self.assertRaises(ValueError):
                check.original(sample | change, 21)

    def test_review_requires_distinct_aliases_real_scores_and_finite_times(self):
        data = {"candidate": "test", "expressions": check.EXPRESSIONS.copy(), "revealed": True,
                "ratings": dict.fromkeys(check.RATINGS, 5), "blockers": [],
                "playtests": [{"alias": name, "seconds": check.TIMES.copy()}
                              for name in ["one", "two", "three", "four", "five"]]}
        for alias in ("ONE ", "", "    ", 5):
            data["playtests"][4]["alias"] = alias
            with self.assertRaisesRegex(ValueError, "distinct"):
                check.review(data, "test")
        data["playtests"][4]["alias"] = "five"
        for time in (float("inf"), True, -3, 0, float("nan")):
            data["playtests"][4]["seconds"]["meal"] = time
            with self.assertRaisesRegex(ValueError, "time"):
                check.review(data, "test")
        data["playtests"][4]["seconds"]["meal"] = 5
        for change in ({"blockers": ["door"]}, {"ratings": data["ratings"] | {"faces": 3}}):
            with self.assertRaises(ValueError):
                check.review(data | change, "test")

    def test_expression_names_must_be_identifiable(self):
        data = {"candidate": "test", "ratings": dict.fromkeys(check.RATINGS, 4), "blockers": [],
                "playtests": [{"alias": str(i), "seconds": check.TIMES.copy()} for i in range(5)],
                "expressions": check.EXPRESSIONS[:10] + ["Unclear"] * 2, "revealed": True}
        check.review(data, "test")
        for change in (dict(expressions=["Unclear"] * 3 + check.EXPRESSIONS[3:]),
                       dict(expressions=check.EXPRESSIONS[:-1]), dict(expressions=None),
                       dict(expressions=check.EXPRESSIONS[:-1] + ["Maybe"]), dict(revealed=False)):
            with self.assertRaisesRegex(ValueError, "expressions?"):
                check.review(data | change, "test")

    def test_review_bound_to_evidence_and_actual_task_times(self):
        # Synthetic test fixture only. No playtest results are shipped.
        data = {"candidate": "test", "expressions": check.EXPRESSIONS.copy(), "revealed": True,
                "ratings": dict.fromkeys(check.RATINGS, 4), "blockers": [],
                "playtests": [{"alias": str(i), "seconds": check.TIMES.copy()} for i in range(5)]}
        check.review(data, "test")
        with self.assertRaisesRegex(ValueError, "different"):
            check.review(data, "other build")
        data["playtests"][0]["seconds"]["meal"] = None
        data["playtests"][1]["seconds"]["meal"] = 50
        with self.assertRaisesRegex(ValueError, "meal"):
            check.review(data, "test")


class ReviewKit(unittest.TestCase):
    def test_review_stays_offline_and_escapes_embedded_markup(self):
        marker = "</script><button>unexpected</button>"
        page = kit.page({"title": marker})
        self.assertNotIn(marker, page)
        body = page.split('id="proof">', 1)[1].split("</script>", 1)[0]
        self.assertEqual(json.loads(body)["title"], marker)
        self.assertNotIn("https://", page)
        self.assertNotIn("http://", page)
        self.assertNotIn("%%ANNEX%%", page)
        self.assertEqual(kit.CHECKS.keys(), check.RATINGS)
        self.assertEqual(kit.PROMPTS.keys(), check.TIMES.keys())

    def test_only_offscreen_captures_on_an_identical_build_can_resume(self):
        with TemporaryDirectory() as d:
            exe = Path(d) / "game fixture"
            exe.write_bytes(b"fixture")
            out = Path(d) / "results folder"
            out.mkdir()
            manifest = out / "recording.json"
            with patch.object(kit, "validate", side_effect=lambda _, key: check.digest(key)), \
                    patch.object(kit.subprocess, "run") as game:
                first = kit.record(out, exe, manifest)
                self.assertEqual(len(first["sections"]), len(kit.SIZES) + 2)
                self.assertEqual(game.call_count, len(first["sections"]))
                for call in game.call_args_list:
                    flags = call.args[0]
                    self.assertIn("--capture", flags)
                    self.assertNotIn("--present", flags)
                    self.assertTrue(any(s.startswith("--verify-") for s in flags))
                    self.assertIn("--save-path", flags)
                game.reset_mock()
                self.assertEqual(kit.record(out, exe, manifest), first)
                game.assert_not_called()
                self.assertEqual(kit.verify(out, manifest), first)
                exe.write_bytes(b"different")
                with self.assertRaisesRegex(ValueError, "different build"):
                    kit.record(out, exe, manifest)
                game.assert_not_called()
            with patch.object(kit, "validate", return_value="different"):
                with self.assertRaisesRegex(ValueError, "changed"):
                    kit.verify(out, manifest)

    def test_missing_motion_reels_cannot_be_signed_off(self):
        with TemporaryDirectory() as d:
            with self.assertRaises(ValueError):
                check.motion_reel(Path(d), [], True)


if __name__ == "__main__":
    unittest.main()
