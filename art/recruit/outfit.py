"""Plain undyed linen, loose trousers, short boots and a sash at the waist."""

import character
from wardrobe import (belt, body_masks, boots, covered, eyes, hair, hair_cards, jerkin,
                      sleeves, trousers)


def smock(body, r):
    return jerkin(body, r, material="smock", gap=0.010, low=0.125, collar=0.055, name="smock",
                  close=0.05, sleeved=True, trim=0.02)


def arms(body, r):
    return sleeves(body, r, material="smock", to=0.96, gap=0.010, close=0.012)


def legs(body, r):
    return trousers(body, r, material="trousers", hem=0.56, gap=0.011, name="trousers")


def feet(body, r):
    return boots(body, r, material="boot", cuff="boot", strap="leather", top=0.47,
                 straps_at=(), cuffed=False, gap=0.008)


def waist(body, r):
    return belt(body, r, material="leather", at=0.035)


def cropped(body, r):
    scalp = hair(body, r, gap=0.004, front=0.045, nape=-0.06, side=-0.065, grooves=10,
                 depth=0.002, faces=1800, lift=0.003, material="scalp")
    return [scalp, hair_cards(scalp, r, style="back", length=0.036, width=0.021,
                              layers=(0.003, 0.006, 0.009), counts=(45, 65, 90), seed=23)]


def hide(r, c, fw):
    return covered(r, c, fw, boots_to=0.46)


GARMENTS = {"feet": feet, "legs": legs, "arms": arms, "smock": smock, "waist": waist,
            "hair": cropped, "eyes": eyes}


def dress(body, r, only=None):
    return character.dress(body, r, list(GARMENTS), only, GARMENTS, hide=hide, masks=body_masks)
