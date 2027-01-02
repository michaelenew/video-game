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
    ev +2 loot You travel with the hunters to Harrowgate.
    t=12600 champion hp1000/1000 free ground @-62.0,24.0 y0.0 look 78/0
2027-01-02T01:00:06Z REPLY
    t=13000 champion hp1000/1000 @-62.0,24.0 y0.0 look 78/0
    b65 a four-legged creature d20
2027-01-02T01:00:07Z REPLY
    You lift the quarry plate. Take it to your hunter by the road.
    t=14000 champion hp1000/1000 @-80.0,30.0 y0.0 look 78/0
2027-01-02T01:00:08Z REPLY
    Your hunter cuts a notch in your token.
    t=15000 champion hp1000/1000 @-91.0,40.0 y0.0 look 78/0
"""


class LedgerTest(unittest.TestCase):
    def test_every_stretch_ends_at_its_event(self):
        with tempfile.NamedTemporaryFile("w", suffix=".log", delete=False) as f:
            f.write(LOG)
        try:
            r, lesson, deaths, last, camp = wl.rows(f.name)
        finally:
            os.remove(f.name)
        self.assertFalse(camp)
        self.assertEqual(r, [600, 5400, 6000, 600, 400, 1000, 1000])
        self.assertEqual(deaths, 0)
        self.assertEqual(last, 15000)
        self.assertEqual(wl.mmss(6000), "1:40")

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
        log = LOG.replace("""    t=13000 champion hp1000/1000 @-62.0,24.0 y0.0 look 78/0
    b65 a four-legged creature d20""", """    ev +5 windup b65 WINDUP charge 39/66f -- a line churns along the floor from it, 12 m long d12
    ev +9 windup b65 WINDUP stomp 30/40f d30
    ev +12 hit -350 from L10 swing 10f hp650
    t=13000 champion hp1000/1000 @-62.0,24.0 y0.0 look 78/0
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
