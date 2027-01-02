"""walk-ledger.py: stretches from a synthetic run log."""
import importlib.util
import os
import tempfile
import unittest

_spec = importlib.util.spec_from_file_location(
    "walk_ledger", os.path.join(os.path.dirname(__file__), "walk-ledger.py"))
wl = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(wl)

LOG = """2027-01-02T01:00:00Z CALL
    start underfall novice
2027-01-02T01:00:01Z REPLY
    t=0 recruit hp1000/1000 free ground @-21.0,23.8 y45.0 look 78/0
2027-01-02T01:00:02Z REPLY
    t=600 recruit hp1000/1000 free ground @-70.0,30.0 y36.0 look 78/0
2027-01-02T01:00:03Z REPLY
    t=6000 recruit hp1000/1000 free ground @0.5,535.0 y5.8 look 78/0
2027-01-02T01:00:04Z REPLY
    t=12000 recruit hp1000/1000 free ground @-28.0,558.0 y190.0 look 78/0
2027-01-02T01:00:05Z REPLY
    ev +1 loot Two days later, the relief party reaches Harrowgate.
    t=12600 recruit hp1000/1000 free ground @-62.0,24.0 y0.0 look 78/0
2027-01-02T01:00:06Z REPLY
    t=13000 recruit hp1000/1000 @-62.0,24.0 y0.0 look 78/0
    b65 a four-legged creature d20
2027-01-02T01:00:07Z REPLY
    You lift the quarry plate. Take it to one of the hunters in camp.
    t=14000 recruit hp1000/1000 @-80.0,30.0 y0.0 look 78/0
2027-01-02T01:00:08Z REPLY
    ev +0 loot You become the Champion.
    ev +0 loot The Champion cuts a notch in your token.
    t=15000 champion hp1000/1000 @-91.0,40.0 y0.0 look 78/0
"""

# The order before 2027-01-02: the class at the summit, the notch on the road.
OLD = LOG.replace("Two days later, the relief party reaches Harrowgate.",
                  "You travel with the hunters to Harrowgate.").replace(
    "    ev +0 loot You become the Champion.\n", "")


def read(log, what):
    with tempfile.NamedTemporaryFile("w", suffix=".log", delete=False) as f:
        f.write(log)
    try:
        return what(f.name)
    finally:
        os.remove(f.name)


class LedgerTest(unittest.TestCase):
    def test_every_stretch_ends_at_its_event(self):
        with tempfile.NamedTemporaryFile("w", suffix=".log", delete=False) as f:
            f.write(LOG)
        try:
            r, lesson, deaths, last, camp = wl.rows(f.name)
        finally:
            os.remove(f.name)
        self.assertFalse(camp)
        self.assertEqual(r, [600, 5400, 6000, 600, 400, 1000, 1000, 0])
        self.assertEqual(deaths, 0)
        self.assertEqual(last, 15000)
        self.assertEqual(wl.mmss(6000), "1:40")

    def test_the_class_is_taken_at_the_plate_not_the_summit(self):
        ev = read(LOG, wl.ledger)[0]
        self.assertEqual((ev["summit"], ev["plate"], ev["choice"], ev["notch"]),
                         (12600, 15000, 15000, 15000))

    def test_a_log_of_the_old_order_still_reads(self):
        r, _, _, _, _ = read(OLD, wl.rows)
        self.assertEqual(r, [600, 5400, 6000, 600, 400, 1000, 1000, 0])
        self.assertEqual(read(OLD, wl.ledger)[0]["choice"], 12600)

    def test_the_recruits_camp_starts_have_no_earlier_stretches(self):
        for start in ("recruit_camp", "recruit_hunt", "recruit_hunt_bare", "recruit_hunter champion"):
            r, _, _, _, camp = read(LOG.replace("underfall novice", start), wl.rows)
            self.assertTrue(camp, start)
            self.assertEqual(r[:4], [None] * 4)

    def test_a_start_that_begins_late_is_counted_from_its_first_frame(self):
        log = LOG.replace("underfall novice", "recruit_hunt").replace("t=0 ", "t=1204 ")
        r, _, _, last, camp = read(log, wl.rows)
        self.assertTrue(camp)
        self.assertEqual(r[4], 13000 - 1204)
        self.assertEqual(last, 15000 - 1204)

    def test_camp_start_has_no_earlier_stretches(self):
        log = LOG.replace("start underfall novice", "start harrowgate champion")
        with tempfile.NamedTemporaryFile("w", suffix=".log", delete=False) as f:
            f.write(log)
        try:
            r, _, _, _, camp = wl.rows(f.name)
        finally:
            os.remove(f.name)
        self.assertTrue(camp)
        self.assertEqual(r[:4], [None] * 4)


class CountsTest(unittest.TestCase):
    def test_threats_and_blows_are_counted_in_the_stretch_they_happen(self):
        log = LOG.replace("""    t=13000 recruit hp1000/1000 @-62.0,24.0 y0.0 look 78/0
    b65 a four-legged creature d20""", """    ev +5 windup b65 WINDUP charge 39/66f -- a line churns along the floor from it, 12 m long d12
    ev +9 windup b65 WINDUP stomp 30/40f d30
    ev +12 hit -350 from L10 swing 10f hp650
    t=13000 recruit hp1000/1000 @-62.0,24.0 y0.0 look 78/0
    b65 a four-legged creature d20""")
        with tempfile.NamedTemporaryFile("w", suffix=".log", delete=False) as f:
            f.write(log)
        try:
            ev = wl.ledger(f.name)[0]
        finally:
            os.remove(f.name)
        # the windup at 30 m is not a moment to act; the one at 12 m is. A wind-up line names the
        # quarry, so the quarry is sighted by then and the counts land in the hunt stretch.
        self.assertEqual(ev["__counts"]["hunt"], [1, 1])
        self.assertEqual(ev["__counts"]["walk"], [0, 0])


if __name__ == "__main__":
    unittest.main()
