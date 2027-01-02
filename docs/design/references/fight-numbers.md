# Fight numbers from Dark Souls, Elden Ring and Monster Hunter

Scope: outside reference points for comparing our own fights on one sheet (dodges,
dodge window, hits to kill, safe hit window, hits taken, length and count). It
describes those games, not ours. Researched 2027-01-02.

## How far to trust this

- **[opened]**: read on the page itself, 2027-01-02, on `darksouls.wiki.fextralife.com`,
  `darksouls.fandom.com` or `eldenring.wiki.gg`. Fandom's ordinary pages answered
  with a bot check (403), so its pages were read as wikitext through that wiki's
  own `api.php`; the links below are the ordinary page links.
- **[search]**: from a search tool's summary of a result, which can garble or
  misattribute. Check a figure before leaning on it.
- Most are community measurements or wiki entries, not datamines, and wikis
  disagree with each other and with themselves.
- **computed** is arithmetic on [opened] figures and formulas, with the stated
  assumptions. **[memory]** is the researcher's recollection, unchecked.
  **estimate** is a judgement. **not found** means looked for and not found.
- Frames to seconds: 30 fps frames / 30, 60 fps frames / 60.

## 1. Dodge windows (player invulnerability)

| Game, roll | i-frames | Seconds | Whole roll | Source |
| --- | --- | --- | --- | --- |
| DS1 fast (load up to 25%) | 11 (fps not stated; 30 assumed) | 0.37 | 21-24 f (0.70-0.80 s) | [opened] [Fandom, Rolling](https://darksouls.fandom.com/wiki/Rolling) |
| DS1 mid (26-50%) | 11 | 0.37 | 31-33 f (1.03-1.10 s) | same |
| DS1 fat (51-100%) | 11 | 0.37 | 46-48 f (1.53-1.60 s) | same |
| DS1 with Dark Wood Grain Ring (load up to 25%) | 13 | 0.43 | 19-22 f | same |
| DS1 backstep | 4 (8 with the ring) | 0.13 | not given | [opened] [Fandom, Backstep](https://darksouls.fandom.com/wiki/Backstep) |
| DS3 fast and mid (under 70%) | about 26 at 60 fps | 0.43 | not found | [search] [DS3 wikidot](https://darksouls3.wikidot.com/combat-game-mechanics) |
| DS3 fat (over 70%) | about 24 at 60 fps | 0.40 | not found | same |
| Elden Ring light and medium (under 70%) | 14 at 30 fps (17 with a talisman) | 0.47 | not given | [opened] [wiki.gg, I-Frame](https://eldenring.wiki.gg/wiki/I-Frame) (page marked a stub) |
| Elden Ring heavy (over 70%) | 13 at 30 fps | 0.43 | recovery "almost twice as long" | same; [Vagabond](https://eldenring.wiki.gg/wiki/Vagabond) [opened] |
| MHW roll, no skill | 7 at 30 fps (others say 6 or 9) | 0.23 (0.20-0.30) | not found | [search] [Steam](https://steamcommunity.com/app/582010/discussions/0/1743355067123845783) |
| MHW roll, Evade Window 5 | 12 at 30 fps (one post: 15) | 0.40 | not found | same |
| MH Rise roll | 4 base, +1 a level, 9 at level 5, at 30 fps (disputed) | 0.13-0.30 | not found | [search] [GameFAQs test thread](https://gamefaqs.gamespot.com/boards/300976-monster-hunter-rise/79435450) |
| MHW superman dive | count not found; said to cover the whole dive | not found | long recovery | [search] [Steam](https://steamcommunity.com/app/582010/discussions/0/2626094636170618389) |

- DS1 rolls differ in recovery, not in i-frames. The same page says a mid or
  fat roll also has frames that take 1.4x damage (14 mid, 25 fat). An older
  GameFAQs figure of 13/11/9 by load is dropped.
- Elden Ring's Vagabond starts in heavy load (77.97%) with his full kit [opened].
- DS3 backstep: forum says none
  ([Steam](https://steamcommunity.com/app/374320/discussions/0/357284767252869804/)) [search].
- **Enemy wind-up and active frames:** not found on any opened page.

## 2. Health, damage and hits

### Dark Souls 1

| Thing | Figure | Source |
| --- | --- | --- |
| Undead (Hollow) Soldier, Undead Burg, HP | 85; physical defence 103 (Parish: 102, 131) | [opened] [Fextralife](https://darksouls.wiki.fextralife.com/Undead_Soldier), [Fandom](https://darksouls.fandom.com/wiki/Hollow_Soldier) |
| Soldier's attacks, raw, and speed | sword swing 172 slow, shield bash 157 slow; spear poke 180 slow, double stab 167 fast, running stab 195 medium | [opened] [Fandom](https://darksouls.fandom.com/wiki/Hollow_Soldier) |
| Plain Hollow, Undead Burg, HP | 53 (defence 77) | [search] [wikidot](https://darksouls.wikidot.com/hollow) |
| Longsword +0 | 80 physical, C/C, MV 100 for a one-handed light hit, 120 two-handed | [opened] [Fandom, Longsword](https://darksouls.fandom.com/wiki/Longsword), [Damage](https://darksouls.fandom.com/wiki/Damage_(Dark_Souls)) |
| Broadsword +0 (Knight) | 82 physical, C/C | [opened] [Fandom](https://darksouls.fandom.com/wiki/Broadsword) |
| Warrior start | level 4; Vit 11, End 12, Str 13, Dex 13 | [opened] [Fandom](https://darksouls.fandom.com/wiki/Warrior) |
| Knight start | level 5; Vit 14, Str 11, Dex 11 | [opened] [Fandom](https://darksouls.fandom.com/wiki/Knight) |
| Starting HP by vitality | Warrior (11) **594**, Knight (14) **659** | [opened] [Fandom, Vitality](https://darksouls.fandom.com/wiki/Vitality_(Dark_Souls)) |
| Asylum Demon HP, defence | 813, 83 | [opened] [Fextralife](https://darksouls.wiki.fextralife.com/Asylum_Demon) |
| Asylum Demon raw attacks | hammer drive and swing 190, double swing 200 each, backswing and scoop 205, smash 248, leaping smash 275, butt slam 305 | [opened] [Fandom](https://darksouls.fandom.com/wiki/Asylum_Demon) |
| Asylum Demon, the plunge | "typically deal 1/4 of its health bar" | same |
| Taurus Demon HP, defence | 1,215, 103 | [opened] [Fextralife](https://darksouls.wiki.fextralife.com/Taurus_Demon), [Fandom](https://darksouls.fandom.com/wiki/Taurus_Demon) |
| Taurus Demon raw attacks | horizontal swing 315, jumping pound 349, ground stab 315, standing pound 315 | [opened] [Fandom](https://darksouls.fandom.com/wiki/Taurus_Demon) |
| Taurus kill by plunging attack | 3-5 plunges | [search] [Steam](https://steamcommunity.com/app/211420/discussions/0/648814213785277565/) |

**Longsword hits at starting stats (computed).** The formulas are [opened]:
[scaling](https://darksouls.fandom.com/wiki/Parameter_Bonus) (C is 51-80%, Str or Dex 13 gives a 15.5% rating)
and [defence](https://darksouls.fandom.com/wiki/Damage_(Dark_Souls)). The sword's exact C value was not given,
so the Warrior's attack is 93-100. Light hits, +0, no buffs, no counters.

| Target | Damage one-handed | Hits | Damage two-handed | Hits |
| --- | --- | --- | --- | --- |
| Burg soldier, 85 HP | 31-38 | 3 | 48-55 | 2 |
| Asylum Demon, 813 HP | 41-47 | 18-20 (14-15 after a 1/4 plunge) | 57-66 | 13-15 |
| Taurus Demon, 1,215 HP | 31-38 | 32-39 | 48-55 | 22-26 |

Raw enemy attacks are before the player's armour, so hits to die from them are a
floor: on 594 HP, at least 4 from a soldier, 2 from the Taurus Demon, 2-4 from
the Asylum Demon.

### Dark Souls 3

| Thing | Figure | Source |
| --- | --- | --- |
| High Wall Hollow Soldier HP | 167 (another gives a range, 83-320); the opened Fandom page leaves HP blank | [search] [Prima](https://primagames.com/eguides/dark-souls-iii-eguide-steam/the-bestiary/high-wall-of-lothric), [Fextralife](https://darksouls3.wiki.fextralife.com/Hollow_Soldier) |
| Long Sword +0 | 110 physical, D/D | [opened] [Fandom](https://darksouls.fandom.com/wiki/Long_Sword) |
| Knight start | level 9, Vigor 12 | [opened] [Fandom](https://darksouls.fandom.com/wiki/Knight_(Dark_Souls_III)) |
| Knight starting HP | **454** | [opened] [Fandom, Vigor](https://darksouls.fandom.com/wiki/Vigor_(Dark_Souls_III)) |
| Iudex Gundyr HP | 1,037 | [opened] [Fandom](https://darksouls.fandom.com/wiki/Iudex_Gundyr) |
| Vordt HP | 1,328 | [opened] [Fandom](https://darksouls.fandom.com/wiki/Vordt_of_the_Boreal_Valley) |
| Gundyr and Vordt damage per hit | not found | |
| Gundyr fight time budget | about 5 minutes | [search] [gameswelt.de](https://www.gameswelt.de/dark-souls-iii/komplettloesung/loesung-durch-die-dunkelheit-255949/3) |

### Elden Ring

| Thing | Figure | Source |
| --- | --- | --- |
| Soldier of Godrick (tutorial boss) HP | 384 (ordinary Godrick Soldiers 192-317) | [opened] [wiki.gg](https://eldenring.wiki.gg/wiki/Godrick_Soldier) |
| Vagabond start | level 9, Vigor 15, **522 HP**, Str 14, Dex 13 | [opened] [wiki.gg](https://eldenring.wiki.gg/wiki/Vagabond) |
| Longsword +0 | 110 physical, D/D | [opened] [wiki.gg](https://eldenring.wiki.gg/wiki/Longsword) |
| Margit HP (Stormveil) | 4,174; 10% weak to slash | [opened] [wiki.gg](https://eldenring.wiki.gg/wiki/Margit,_the_Fell_Omen) |
| Damage of Margit's or the soldier's hits | not on the opened pages | |

### Monster Hunter World and Rise

No Monster Hunter page was opened.

| Thing | Figure | Source |
| --- | --- | --- |
| Great Jagras low-rank HP | about 1,408 solo, 1,892 duo, 2,816 for 3-4 (another database: base 2,200) | [search] [Fextralife](https://monsterhunterworld.wiki.fextralife.com/Great_Jagras), [Kiranico](https://mhworld.kiranico.com/en/monsters/zJ1Sb/great-jagras) |
| Great Izuchi low-rank HP (Rise) | 1,920 | [search] [Kiranico](https://mhrise.kiranico.com/data/quests/2088575904) |
| Pukei-Pukei low-rank HP | not found | |
| Iron Katana I attack (displayed) | 264 | [search] [Samurai Gamers](https://samurai-gamers.com/monsterhunterworld/iron-katana-weapon-stats/) |
| Its move "power" (read as motion values) | 12 thrust, 21 overhead, 24 step slash, 38 spirit roundslash | [search] [Kiranico](https://mhworld.kiranico.com/en/weapons/JOuEiV/iron-katana-i) |
| Great Jagras attack base damage | bite 30, overpowering attack 60, dash 20 | [search] [Monster Hunter Wiki](https://monsterhunterwiki.org/wiki/Great_Jagras_(MHWorld)) |
| Hunter health | 100 at start (food raises it to 150) | [memory] |
| Faints that fail a quest | 3, shared by the party | [search] [Monster Hunter Wiki](https://monsterhunterwiki.org/wiki/MHWorld/Quests/Assignments), [Steam](https://steamcommunity.com/app/582010/discussions/0/2840039920170048440) |
| New player's hunt | 14-20 min typical, first hunt up to 40 | [search] [Steam](https://steamcommunity.com/app/582010/discussions/0/3084382396862455632) |
| Practised hunt (weak: gear, rank and even which Jagras quest unstated) | about 3 min, best quoted 1:40 | [search] [Fextralife comments](https://monsterhunterworld.wiki.fextralife.com/The_Greatest_Jagras) |
| Rise hunts in general | 10-30 min | [search] [Steam](https://steamcommunity.com/app/1446780/discussions/0/5188757896265189410) |

**Jagras hits to kill (estimate, rough):** true raw is the displayed attack / 3.3,
so 80 [memory]. At a motion value near 22 and a hitzone of 50-80%, one hit does
about 9-14, so 1,408 HP takes **about 100-160 hits**. Great Izuchi not worked out.

## 3. Openings and telegraphs

No opened page gives wind-up, active or recovery frames. These are the pages'
own words, quoted [opened].

- **Undead Soldier** ([Fextralife](https://darksouls.wiki.fextralife.com/Undead_Soldier)): "Hold back with
  attacking and let them initiate. Block or dodge their attack and counter it
  quickly." And: "Very easy to parry as they are slow with their movement."
- **Asylum Demon** ([Fextralife](https://darksouls.wiki.fextralife.com/Asylum_Demon)): "Wait for him to begin an
  attack, then counter or continue circling around him. Try to position yourself
  behind his left leg".
- **Taurus, standing smash** ([Fextralife](https://darksouls.wiki.fextralife.com/Taurus_Demon)): "This one has a
  long, obvious buildup where he raises his Greataxe before bringing it down. It
  can be efficiently avoided by circling around to his back which also presents a
  good opening to deal damage."
- **Taurus, horizontal swing** ([Fandom](https://darksouls.fandom.com/wiki/Taurus_Demon)): "you can roll
  towards the Demon and go under the attack, which will allow you to get some
  quick hits in."
- **Iudex Gundyr** ([Fandom](https://darksouls.fandom.com/wiki/Iudex_Gundyr)): "Rolling either behind him,
  through his attacks or both will allow the player to punish Gundyr with several
  hits at a time."
- **Vordt** ([Fandom](https://darksouls.fandom.com/wiki/Vordt_of_the_Boreal_Valley)): "Be aggressive after each
  charge burst, three hits then roll away."
- **Margit** ([wiki.gg](https://eldenring.wiki.gg/wiki/Margit,_the_Fell_Omen)): "there are two types of
  attacks that leave him open consistently: overhead strikes and ground stabs."
  After the jumping stab "there is a delay after the stab before he can begin
  attacking again." The page also describes delayed swings meant to punish an
  early dodge.

Others, not opened:

- MHW stun from weapons: the monster is down about 7-8 s
  ([Fextralife, KO](https://monsterhunterworld.wiki.fextralife.com/KO)) [search].
- Great Jagras belly flop recovery, roar and exhaustion durations: **not found**.
- Working ranges, **[memory], not measured**: early Souls wind-up 0.5-1.0 s and
  recovery 0.7-2 s (1-3 light hits); MH small openings 1-2 s, topples 5-10 s.

### Telegraph length against reaction time

No GDC talk or Game Maker's Toolkit figure was found. These are developer
blogs, so rules of thumb.

- 0.25 s as the working reaction time, plus a buffer
  ([GDKeys](https://gdkeys.com/keys-to-combat-design-1-anatomy-of-an-attack/)) [search].
- Seeing to pressing is over 0.3 s for an average player; understanding the cue
  is the slow part
  ([note.com](https://note.com/darkangels_417/n/nb520b22d60f7?hl=en)) [search].
- Basic enemies 0.3-0.6 s
  ([CodingQuests](https://codingquests.io/labs/attack-telegraphs)) [search].
- Fast attacks 0.3-0.5 s, heavy attacks 0.6-1.0 s
  ([Cotorano](https://bgm.cotorano.com/blog/enemy-telegraph-sound-cue-before-attack/)) [search].

## 4. Comparison sheet

Each figure is marked: O = [opened], C = computed from opened figures, S =
[search], E = estimate (includes anything from memory). Dodges needed is
estimated everywhere: no source counts it. It means enemy attacks a player
typically has to get out of the way of in one winning fight. Hits to kill are
one-handed light hits unless said.

| Fight | 1. Dodges needed | 2. Dodge window (player) | 3. Hits to kill | 4. Safe hit window | 5. Hits to die | 6. Length, count |
| --- | --- | --- | --- | --- | --- | --- |
| DS1 Burg soldier, Warrior, longsword | 1-2 (E) | 11 f = 0.37 s (O; 30 fps assumed) | 3; 2 two-handed (C; 85 HP O) | 0.7-1.5 s, 1-2 hits (E); "counter it quickly" (O) | at least 4 raw, likely 5-8 (C floor, E) | 3-10 s, 1-3 at once (E) |
| DS1 Taurus Demon, longsword, no plunges | 8-15 (E) | 0.37 s (O) | 32-39; 22-26 two-handed (C; 1,215 HP O); 3-5 plunges (S) | 1-2 s, 1-3 hits (E); "some quick hits" (O) | 2-3 (C floor 2; raw 315-349 O) | 2-5 min, 1 (E) |
| DS3 High Wall hollow, longsword | 1-2 (E) | 26 f at 60 = 0.43 s (S) | 2 (E; 167 HP S) | 0.7-1.5 s, 1-3 hits (E) | 5-8 (E; player HP 454 O) | 3-10 s, 1-4 at once (E) |
| DS3 Iudex Gundyr, longsword | 15-30 (E) | 0.43 s (S) | 9-14 (E; 1,037 HP O) | 1-2 s, 1-3 hits (E); "several hits" (O) | 3-4 (E) | 1.5-5 min, 1 (E; 5 min budget S) |
| ER Soldier of Godrick, Vagabond, longsword | 1-3 (E) | 13 f at 30 = 0.43 s heavy load, 14 f = 0.47 s lighter (O) | 3-5 (E; 384 HP O) | 0.7-1.5 s, 1-2 hits (E) | 5-8 (E; player HP 522 O) | 10-30 s, 1 (E) |
| ER Margit, Vagabond, longsword, no summons | 25-50 (E) | 0.43-0.47 s (O) | 30-45 (E; 4,174 HP O) | 1-2 s, 1-3 hits (E); overheads and stabs (O) | 2-4 (E; player HP 522 O) | 2-5 min, 1 (E) |
| MHW Great Jagras, Iron Katana I, solo | 20-60, many walked away from (E) | 7 f at 30 = 0.23 s (S) | 100-160 (E; 1,408 HP S) | 1-2 s, 2-4 hits; stun 7-8 s (E; stun S) | 4-6 a cart, 3 carts (E; 3 S) | 14-20 min new (S), about 3 practised (weak S); 1 |

### Reading it

- The roll windows are close across the Souls games (0.37-0.47 s). Monster
  Hunter's is about half (search only), and it relies more on positioning.
- A Souls enemy dies in few hits; an early Souls boss takes tens with a starting
  sword, more than this page first estimated for the Taurus Demon (12-18), which
  is why the wikis send a new player up the ladder to plunge.
- Monster Hunter spends several times the hits of a Souls boss and gives more
  slack through health, healing and three faints. This rests partly on estimates.

### What is still unmeasured

- Enemy wind-up, active and recovery frames, and openings in seconds: none.
- Dodges needed, fight lengths and hits to kill outside DS1: estimates.
- Hits taken after armour: no player defence figures were read.
- Damage for DS3 and Elden Ring enemies; all of Monster Hunter (no page opened).
- To replace the estimates with measurements: count dodges, hits and openings
  frame by frame from a recorded no-damage kill of each row.
